import { useEffect, useState } from 'react';
import { DeckPage } from './pages/DeckPage';
import { SetupPage } from './pages/SetupPage';

export function App() {
  const [path, setPath] = useState(() => window.location.pathname);

  useEffect(() => {
    const onPopState = () => setPath(window.location.pathname);
    window.addEventListener('popstate', onPopState);
    return () => window.removeEventListener('popstate', onPopState);
  }, []);

  const navigate = (next: string) => {
    if (window.location.pathname === next) return;
    window.history.pushState({}, '', next);
    setPath(next);
  };

  if (path.startsWith('/setup')) {
    return <SetupPage onNavigateDeck={() => navigate('/')} />;
  }

  return <DeckPage onNavigateSetup={() => navigate('/setup')} />;
}

export default App;
