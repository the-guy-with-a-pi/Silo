import { useEffect, useState } from 'react';
import { chooseModelDirectory, chooseServerBinary, Config } from './config';
import './Settings.css';

interface Props {
  config: Config;
  onSave: (config: Config) => Promise<void>;
}

function Settings({ config, onSave }: Props) {
  const [draft, setDraft] = useState(config);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => setDraft(config), [config]);

  async function browseServer() {
    try {
      const path = await chooseServerBinary();
      if (path) setDraft({ ...draft, serverPath: path, runtimeOverride: true });
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function browseModels() {
    try {
      const path = await chooseModelDirectory();
      if (path) setDraft({ ...draft, modelDirectory: path, selectedModelPath: '' });
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function save() {
    setSaving(true);
    setError(null);
    try {
      await onSave(draft);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="settings-page">
      <div className="eyebrow">PREFERENCES</div>
      <h1>Settings</h1>
      <section className="settings-section">
        <h2>Model runtime</h2>
        <p>Silo bundles llama.cpp for Vulkan on Windows and Metal on Apple Silicon. The bundled engine is selected automatically.</p>
        <label className="setting-label" htmlFor="server-path">llama-server override (optional)</label>
        <div className="setting-path">
          <input id="server-path" value={draft.serverPath}
            onChange={event => setDraft({
              ...draft,
              serverPath: event.target.value,
              runtimeOverride: Boolean(event.target.value.trim()),
            })}
            placeholder="Bundled llama.cpp is used when this is empty" />
          <button className="secondary-button" onClick={browseServer}>Override</button>
        </div>
        <p className="setting-help">An override is for advanced troubleshooting; leave empty to use Silo’s bundled runtime.</p>

        <label className="setting-label" htmlFor="model-path">GGUF model folder</label>
        <div className="setting-path">
          <input id="model-path" value={draft.modelDirectory}
            onChange={event => setDraft({ ...draft, modelDirectory: event.target.value, selectedModelPath: '' })}
            placeholder="Folder containing your .gguf model files" />
          <button className="secondary-button" onClick={browseModels}>Browse</button>
        </div>
        <p className="setting-help">New installs use Documents/Silo/Models automatically. Existing LM Studio folders can still be selected here.</p>
      </section>

      <section className="settings-section">
        <h2>Memory fit</h2>
        <p>When enabled, llama.cpp estimates device memory and adjusts model offload and context to fit. It can use system RAM when a model does not fit entirely in VRAM; speed depends on the model and hardware.</p>
        <label className="preference-row">
          <span><strong>Automatically fit VRAM</strong><small>Keep at least 1.5 GB headroom and a 4K minimum context.</small></span>
          <input type="checkbox" checked={draft.autoTuneEnabled}
            onChange={event => setDraft({ ...draft, autoTuneEnabled: event.target.checked })} />
        </label>
      </section>

      <section className="settings-section">
        <h2>Engine availability</h2>
        <div className="availability-row">
          <strong>llama.cpp</strong><span className="availability-ready">Bundled · Vulkan / Metal</span>
          <small>Handles GGUF with automatic GPU fit and CPU offload.</small>
        </div>
        <div className="availability-row">
          <strong>OpenAI-compatible API</strong><span className="availability-ready">Available while loaded</span>
          <small>http://127.0.0.1:9931/v1 — localhost only; no API key is configured.</small>
        </div>
        <div className="availability-row">
          <strong>AirLLM</strong><span className="availability-pending">Not available yet</span>
          <small>AirLLM uses Transformers checkpoints, not GGUF. Auxiliary MTP draft files also are not standalone chat models; download the main model GGUF.</small>
        </div>
        <p className="setting-help">Anthropic-compatible routing, coding-agent tools, and infinite-context services are not active in this build; no switches are shown for unimplemented features.</p>
      </section>
      {error && <p className="chat-error" role="alert">{error}</p>}
      <button className="primary-button save-settings" disabled={saving} onClick={save}>
        {saving ? 'Saving…' : 'Save settings'}
      </button>
    </div>
  );
}

export default Settings;
