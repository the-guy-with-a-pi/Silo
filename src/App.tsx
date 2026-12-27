import { useEffect, useState } from 'react';
import Chat from './Chat';
import Models from './Models';
import Settings from './Settings';
import {
  Config,
  EngineStatus,
  LocalModel,
  getConfig,
  getEngineStatus,
  listModels,
  saveConfig,
  startEngine,
  stopEngine,
} from './config';
import './App.css';

type Page = 'chat' | 'models' | 'settings';

function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [models, setModels] = useState<LocalModel[]>([]);
  const [status, setStatus] = useState<EngineStatus>({ running: false, ready: false, message: null });
  const [page, setPage] = useState<Page>('chat');
  const [chatKey, setChatKey] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    getConfig()
      .then(setConfig)
      .catch((reason: unknown) => setError(reason instanceof Error ? reason.message : String(reason)))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    if (!config?.modelDirectory) {
      setModels([]);
      return;
    }
    listModels(config.modelDirectory)
      .then(setModels)
      .catch((reason: unknown) => {
        setModels([]);
        setError(reason instanceof Error ? reason.message : String(reason));
      });
  }, [config?.modelDirectory]);

  useEffect(() => {
    let active = true;
    const checkStatus = () => {
      getEngineStatus()
        .then(value => { if (active) setStatus(value); })
        .catch((reason: unknown) => {
          if (active) setError(reason instanceof Error ? reason.message : String(reason));
        });
    };
    checkStatus();
    const timer = window.setInterval(checkStatus, 1200);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, []);

  async function persist(next: Config) {
    setError(null);
    try {
      setConfig(await saveConfig(next));
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function chooseModel(path: string) {
    if (config) await persist({ ...config, selectedModelPath: path });
  }

  async function launchModel() {
    if (!config?.serverPath || !config.selectedModelPath) {
      setError('Choose a llama-server executable and a GGUF model in Settings first.');
      setPage('settings');
      return;
    }
    setError(null);
    try {
      await startEngine(config.serverPath, config.selectedModelPath);
      setStatus({ running: true, ready: false, message: null });
      setPage('chat');
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function shutDownModel() {
    try {
      await stopEngine();
      setStatus({ running: false, ready: false, message: null });
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  if (loading) return <main className="loading-screen">Starting Silo...</main>;
  if (!config) {
    return <main className="error-screen"><div className="brand-mark">S</div><h1>Silo couldn't start</h1><p role="alert">{error}</p></main>;
  }

  const selectedModel = models.find(model => model.path === config.selectedModelPath) ?? null;
  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand-mark">S</div>
        <div className="brand-copy"><strong>Silo</strong><span>LOCAL AI WORKSPACE</span></div>
        <span className={`connection-pill ${status.ready ? 'connected' : ''}`}>
          <span />{status.ready ? 'Model ready' : status.running ? 'Loading model' : 'Engine offline'}
        </span>
      </header>
      <div className="app-layout">
        <nav className="sidebar" aria-label="Main navigation">
          <button className={page === 'chat' ? 'nav-item active' : 'nav-item'} onClick={() => setPage('chat')}>Chat</button>
          <button className="new-chat" onClick={() => { setChatKey(value => value + 1); setPage('chat'); }}>+ New chat</button>
          <button className={page === 'models' ? 'nav-item active' : 'nav-item'} onClick={() => setPage('models')}>Models</button>
          <button className={page === 'settings' ? 'nav-item active' : 'nav-item'} onClick={() => setPage('settings')}>Settings</button>
          <div className="sidebar-note">Private inference<br />on your device</div>
        </nav>
        <section className="page-content">
          {error && <div className="global-error" role="alert">{error}<button onClick={() => setError(null)}>Dismiss</button></div>}
          {page === 'chat' && (
            <Chat key={chatKey} models={models} selectedModel={selectedModel} status={status}
              serverConfigured={Boolean(config.serverPath)}
              onChooseModel={chooseModel} onStart={launchModel} onStop={shutDownModel}
              onOpenSettings={() => setPage('settings')} />
          )}
          {page === 'models' && (
            <Models models={models} modelDirectory={config.modelDirectory}
              selectedPath={config.selectedModelPath} onChoose={chooseModel}
              onOpenSettings={() => setPage('settings')} />
          )}
          {page === 'settings' && <Settings config={config} onSave={persist} />}
        </section>
      </div>
    </main>
  );
}

export default App;
