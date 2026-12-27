## Summary

<!-- Describe what this PR changes and why. -->

## Type of Change

- [ ] Bug fix
- [ ] New feature / Widget / Integration
- [ ] Performance / Binary size improvement
- [ ] Host Studio / Tablet PWA UI
- [ ] Documentation / Chore

## Verification Checklist

- [ ] `npm run typecheck` and `npm run build` pass in `frontend/`
- [ ] `cargo fmt --all -- --check` and `cargo check` pass in `backend/`
- [ ] Idle polling workers remain suspended when 0 clients are connected
- [ ] No secrets or telemetry added
- [ ] Tested on desktop Host Studio (`/setup`) and touch viewport (`/`)
