import { useEffect, useState } from 'react';
import { chooseModelDirectory, Config, getConfig, saveConfig } from './config';
import './App.css';

const features = [
  ['localApiEnabled', 'Local API', 'Open a localhost endpoint for compatible tools.'],
  ['agentToolsEnabled', 'Coding tools', 'Enable approval-based file and shell tools.'],
  ['airllmEnabled', 'Large-model overflow', 'Allow oversized models to use disk-backed loading.'],
  ['autoTuneEnabled', 'Automatic tuning', 'Benchmark settings when a model is first loaded.'],
  ['infiniteContextEnabled', 'Extended context', 'Enable the optional conversation memory adapter.'],
] as const;

type FeatureKey = (typeof features)[number][0];

function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [draft, setDraft] = useState<Config | null>(null);
  const [editing, setEditing] = useState(false);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getConfig()
      .then(loaded => {
        setConfig(loaded);
        setDraft(loaded);
      })
      .catch((reason: unknown) => {
        setError(reason instanceof Error ? reason.message : String(reason));
      })
      .finally(() => setLoading(false));
  }, []);

  async function persist(next: Config) {
    setSaving(true);
    setError(null);
    try {
      const saved = await saveConfig({ ...next, setupComplete: true });
      setConfig(saved);
      setDraft(saved);
      setEditing(false);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setSaving(false);
    }
  }

  async function browseForModels() {
    try {
      const directory = await chooseModelDirectory();
      if (directory && draft) setDraft({ ...draft, modelDirectory: directory });
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  if (loading) return <main className="loading-screen">Starting Silo...</main>;
  if (!config || !draft) {
    return (
      <main className="error-screen">
        <div className="brand-mark">S</div>
        <h1>Silo couldn't start</h1>
        <p role="alert">{error ?? 'The local configuration could not be loaded.'}</p>
      </main>
    );
  }

  const showSetup = editing || !config.setupComplete;
  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand-mark">S</div>
        <div className="brand-copy">
          <strong>Silo</strong>
          <span>YOUR LOCAL AI WORKSPACE</span>
        </div>
        <span className="version">v{config.version}</span>
      </header>

      {showSetup ? (
        <section className="content setup">
          <div className="eyebrow">FIRST-RUN SETUP</div>
          <h1>Make Silo yours.</h1>
          <p className="intro">Choose a home for your models and select the features you want available.</p>

          <label className="field-label" htmlFor="model-folder">Model folder</label>
          <div className="folder-picker">
            <input
              id="model-folder"
              value={draft.modelDirectory}
              onChange={event => setDraft({ ...draft, modelDirectory: event.target.value })}
              placeholder="Choose where downloaded models will live"
            />
            <button className="secondary-button" onClick={browseForModels} type="button">Browse</button>
          </div>
          <p className="helper">You can change this later. Existing model files are not moved.</p>

          <div className="feature-heading">
            <div>
              <h2>Optional features</h2>
              <p>Only preferences are saved; unavailable services stay off.</p>
            </div>
          </div>
          <div className="feature-list">
            {features.map(([key, title, description]) => (
              <label className="feature-row" key={key}>
                <span className="feature-copy">
                  <strong>{title}</strong>
                  <span>{description}</span>
                </span>
                <input
                  type="checkbox"
                  checked={draft[key as FeatureKey]}
                  onChange={event => setDraft({ ...draft, [key]: event.target.checked })}
                />
              </label>
            ))}
          </div>

          {error && <p className="error-message" role="alert">{error}</p>}
          <div className="form-footer">
            <span>Settings are stored locally on this device.</span>
            <button className="primary-button" disabled={saving} onClick={() => persist(draft)}>
              {saving ? 'Saving…' : 'Save and continue'}
            </button>
          </div>
        </section>
      ) : (
        <section className="content workspace">
          <div className="eyebrow">WORKSPACE</div>
          <h1>You’re set up.</h1>
          <p className="intro">Your preferences are saved. Silo’s inference engine is not connected in this build, so no model is running yet.</p>

          <div className="status-card">
            <span className="status-indicator" />
            <div>
              <strong>Inference engine</strong>
              <span>Not connected</span>
            </div>
            <span className="status-badge">OFFLINE</span>
          </div>

          <div className="summary-card">
            <div>
              <span className="summary-label">MODEL FOLDER</span>
              <strong>{config.modelDirectory || 'Not selected'}</strong>
            </div>
            <div>
              <span className="summary-label">OPTIONAL FEATURES</span>
              <strong>{features.filter(([key]) => config[key as FeatureKey]).length} enabled</strong>
            </div>
          </div>

          <button className="secondary-button edit-button" onClick={() => setEditing(true)}>
            Edit setup
          </button>
        </section>
      )}
      <footer className="app-footer">Private by design <span>·</span> Settings stay on this device</footer>
    </main>
  );
}

export default App;
