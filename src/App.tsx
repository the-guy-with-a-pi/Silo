import React, { useEffect, useState } from 'react';
import { getConfig, Config } from './config';

function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    getConfig()
      .then(data => {
        if (!cancelled) setConfig(data);
      })
      .catch((reason: unknown) => {
        if (!cancelled) {
          setError(reason instanceof Error ? reason.message : String(reason));
        }
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  if (loading) return <div>Loading...</div>;
  if (error) return <p role="alert">Could not load Silo configuration: {error}</p>;

  return (
    <div>
      <h1>Silo Application</h1>
      <p>Version: {config?.version}</p>
      <p>Debug Mode: {config?.debug_mode ? 'Enabled' : 'Disabled'}</p>
    </div>
  );
}

export default App;
