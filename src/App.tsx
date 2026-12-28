import { useEffect, useState } from 'react';
import Chat from './Chat';
import Models from './Models';
import ModelStore from './ModelStore';
import Settings from './Settings';
import {
  Config,
  HostTelemetry,
  EngineStatus,
  LocalModel,
  getConfig,
  getEngineStatus,
  getHostTelemetry,
  listModels,
  saveConfig,
  startEngine,
  stopEngine,
} from './config';
import './App.css';

type Page = 'chat' | 'models' | 'store' | 'settings';

function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [models, setModels] = useState<LocalModel[]>([]);
  const [status, setStatus] = useState<EngineStatus>({
    running: false, ready: false, message: null, deviceWarning: null, engine: 'llama.cpp',
    backend: null, device: null, model: null, autoFit: true,
    tokensPerSecond: null, promptTokens: null, completionTokens: null, hasResponse: false,
  });
  const [telemetry, setTelemetry] = useState<HostTelemetry | null>(null);
  const [telemetryError, setTelemetryError] = useState<string | null>(null);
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
    let active = true;
    const sample = () => getHostTelemetry()
      .then(value => {
        if (active) {
          setTelemetry(value);
          setTelemetryError(null);
        }
      })
      .catch((reason: unknown) => {
        if (active) setTelemetryError(reason instanceof Error ? reason.message : String(reason));
      });
    sample();
    const timer = window.setInterval(sample, 5000);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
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
    const model = models.find(item => item.path === config?.selectedModelPath);
    if (!model) {
      setError('The selected file is not a loadable standalone GGUF chat model. Select another model or download one from the model store.');
      return;
    }
    if (!config?.serverPath || !config.selectedModelPath) {
      setError(!config?.serverPath
        ? 'Silo could not find its bundled llama.cpp runtime. Reinstall Silo or choose llama-server in Settings.'
        : 'Choose a GGUF model before loading the engine.');
      setPage('settings');
      return;
    }
    setError(null);
    try {
      await startEngine(config.serverPath, config.selectedModelPath, config.autoTuneEnabled);
      setStatus({
        running: true, ready: false, message: null, deviceWarning: null, engine: 'llama.cpp',
        backend: null, device: null, model: selectedModel?.name ?? null, autoFit: config.autoTuneEnabled,
        tokensPerSecond: null, promptTokens: null, completionTokens: null, hasResponse: false,
      });
      setPage('chat');
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function shutDownModel() {
    try {
      await stopEngine();
      setStatus(previous => ({
        ...previous, running: false, ready: false, message: null, deviceWarning: null,
        model: null, tokensPerSecond: null, promptTokens: null, completionTokens: null, hasResponse: false,
      }));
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
        <span className={`connection-pill ${status.ready || Boolean(config.serverPath) ? 'connected' : ''}`}>
          <span />{status.ready ? 'Model ready' : status.running ? 'Loading model' : config.serverPath ? selectedModel ? 'Ready to load' : 'Choose a model' : 'Runtime unavailable'}
        </span>
      </header>
      <div className="app-layout">
        <nav className="sidebar" aria-label="Main navigation">
          <button className={page === 'chat' ? 'nav-item active' : 'nav-item'} onClick={() => setPage('chat')}>Chat</button>
          <button className="new-chat" onClick={() => { setChatKey(value => value + 1); setPage('chat'); }}>+ New chat</button>
          <button className={page === 'models' ? 'nav-item active' : 'nav-item'} onClick={() => setPage('models')}>Models</button>
          <button className={page === 'store' ? 'nav-item active' : 'nav-item'} onClick={() => setPage('store')}>Model store</button>
          <button className={page === 'settings' ? 'nav-item active' : 'nav-item'} onClick={() => setPage('settings')}>Settings</button>
          <div className="sidebar-note">Private inference<br />on your device</div>
        </nav>
        <section className="page-content">
          {error && <div className="global-error" role="alert">{error}<button onClick={() => setError(null)}>Dismiss</button></div>}
          {page === 'chat' && (
            <Chat key={chatKey} models={models} selectedModel={selectedModel} status={status}
              autoFitEnabled={config.autoTuneEnabled} telemetry={telemetry} telemetryError={telemetryError}
              serverConfigured={Boolean(config.serverPath)}
              onChooseModel={chooseModel} onStart={launchModel} onStop={shutDownModel}
              onOpenSettings={() => setPage('settings')} onOpenStore={() => setPage('store')} />
          )}
          {page === 'models' && (
            <Models models={models} modelDirectory={config.modelDirectory}
              selectedPath={config.selectedModelPath} onChoose={chooseModel}
              onOpenSettings={() => setPage('settings')} />
          )}
          {page === 'store' && (
            <ModelStore modelDirectory={config.modelDirectory} onOpenSettings={() => setPage('settings')}
              onDownloaded={async path => {
                if (config.modelDirectory) {
                  const refreshedModels = await listModels(config.modelDirectory);
                  setModels(refreshedModels);
                  const downloadedModel = refreshedModels.find(model => model.path === path);
                  if (downloadedModel) await chooseModel(downloadedModel.path);
                  setPage('chat');
                }
              }} />
          )}
          {page === 'settings' && <Settings config={config} onSave={persist} />}
        </section>
      </div>
    </main>
  );
}

export default App;
