use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tracing::debug;

use crate::protocol::WeatherState;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
struct OpenMeteoResponse {
    current: Option<OpenMeteoCurrent>,
    daily: Option<OpenMeteoDaily>,
}

#[derive(Debug, Deserialize)]
struct OpenMeteoCurrent {
    temperature_2m: Option<f32>,
    apparent_temperature: Option<f32>,
    weather_code: Option<u16>,
    is_day: Option<u8>,
    wind_speed_10m: Option<f32>,
    relative_humidity_2m: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct OpenMeteoDaily {
    temperature_2m_max: Option<Vec<f32>>,
    temperature_2m_min: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct GeocodingResponse {
    results: Option<Vec<GeocodingItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeocodingItem {
    pub name: String,
    pub country: Option<String>,
    pub admin1: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
}

pub async fn search_locations(
    client: &reqwest::Client,
    query: &str,
) -> Result<Vec<GeocodingItem>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let resp = client
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[
            ("name", q),
            ("count", "6"),
            ("language", "en"),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let parsed = resp
        .json::<GeocodingResponse>()
        .await
        .map_err(|e| e.to_string())?;
    Ok(parsed.results.unwrap_or_default())
}

pub fn spawn_weather_worker(state: Arc<AppState>) {
    tokio::spawn(async move {
        loop {
            let cfg = state.config.read().await.weather.clone();
            if let (Some(lat), Some(lon)) = (cfg.latitude, cfg.longitude) {
                let fahrenheit = cfg.unit.eq_ignore_ascii_case("fahrenheit");
                let temp_unit_param = if fahrenheit { "fahrenheit" } else { "celsius" };
                let wind_unit_param = if fahrenheit { "mph" } else { "kmh" };

                let url = format!(
                    "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m,relative_humidity_2m&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1&temperature_unit={}&wind_speed_unit={}",
                    lat, lon, temp_unit_param, wind_unit_param
                );

                match state.http_client.get(&url).send().await {
                    Ok(resp) if resp.status().is_success() => {
                        if let Ok(data) = resp.json::<OpenMeteoResponse>().await {
                            let cur = data.current;
                            let daily = data.daily;
                            let code = cur.as_ref().and_then(|c| c.weather_code);
                            let weather_state = WeatherState {
                                configured: true,
                                city: cfg.city.clone(),
                                temperature: cur.as_ref().and_then(|c| c.temperature_2m),
                                apparent_temperature: cur
                                    .as_ref()
                                    .and_then(|c| c.apparent_temperature),
                                high: daily
                                    .as_ref()
                                    .and_then(|d| d.temperature_2m_max.as_ref())
                                    .and_then(|v| v.first().copied()),
                                low: daily
                                    .as_ref()
                                    .and_then(|d| d.temperature_2m_min.as_ref())
                                    .and_then(|v| v.first().copied()),
                                humidity: cur
                                    .as_ref()
                                    .and_then(|c| c.relative_humidity_2m)
                                    .map(|h| h.round() as u8),
                                wind_speed: cur.as_ref().and_then(|c| c.wind_speed_10m),
                                wind_unit: if fahrenheit {
                                    "mph".to_string()
                                } else {
                                    "km/h".to_string()
                                },
                                temp_unit: if fahrenheit {
                                    "°F".to_string()
                                } else {
                                    "°C".to_string()
                                },
                                weather_code: code,
                                condition: wmo_description(code.unwrap_or(0)).to_string(),
                                is_day: cur
                                    .as_ref()
                                    .and_then(|c| c.is_day)
                                    .map(|d| d != 0)
                                    .unwrap_or(true),
                                updated_at: Some(Utc::now().to_rfc3339()),
                            };
                            state.update_weather(weather_state).await;
                        }
                    }
                    Ok(resp) => {
                        debug!("Open-Meteo HTTP {}", resp.status());
                    }
                    Err(e) => {
                        debug!("Open-Meteo fetch failed: {}", e);
                    }
                }
            }

            let wait_mins = cfg.refresh_minutes.clamp(5, 120) as u64;
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(wait_mins * 60)) => {},
                _ = state.weather_refresh_notify.notified() => {},
            }
        }
    });
}

fn wmo_description(code: u16) -> &'static str {
    match code {
        0 => "Clear",
        1 => "Mostly Clear",
        2 => "Partly Cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 | 53 | 55 => "Drizzle",
        56 | 57 => "Freezing Drizzle",
        61 | 63 | 65 => "Rain",
        66 | 67 => "Freezing Rain",
        71 | 73 | 75 | 77 => "Snow",
        80 | 81 | 82 => "Showers",
        85 | 86 => "Snow Showers",
        95 => "Thunderstorm",
        96 | 99 => "Severe Storm",
        _ => "Cloudy",
    }
}
