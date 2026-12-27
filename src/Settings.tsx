import { useEffect, useState } from 'react';
import { chooseModelDirectory, chooseServerBinary, Config } from './config';
import './Settings.css';

interface Props {
  config: Config;
  onSave: (config: Config) => Promise<void>;
}

const preferences = [
  ['localApiEnabled', 'Local API server'],
  ['agentToolsEnabled', 'Agentic coding tools'],
  ['airllmEnabled', 'Large-model overflow'],
  ['autoTuneEnabled', 'Auto-tuning benchmarks'],
  ['infiniteContextEnabled', 'Infinite context adapter'],
] as const;

type PreferenceKey = (typeof preferences)[number][0];

function Settings({ config, onSave }: Props) {
  const [draft, setDraft] = useState(config);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => setDraft(config), [config]);

  async function browseServer() {
    try {
      const path = await chooseServerBinary();
      if (path) setDraft({ ...draft, serverPath: path });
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
        <h2>Inference engine</h2>
        <p>Select the llama.cpp server executable to run your models locally.</p>
        <label className="setting-label" htmlFor="server-path">llama-server executable</label>
        <div className="setting-path">
          <input id="server-path" value={draft.serverPath}
            onChange={event => setDraft({ ...draft, serverPath: event.target.value })}
            placeholder="Select llama-server (llama-server.exe on Windows)" />
          <button className="secondary-button" onClick={browseServer}>Browse</button>
        </div>
        <p className="setting-help">Silo launches it on localhost port 9931. On Windows, choose a Vulkan build for AMD GPUs.</p>

        <label className="setting-label" htmlFor="model-path">GGUF model folder</label>
        <div className="setting-path">
          <input id="model-path" value={draft.modelDirectory}
            onChange={event => setDraft({ ...draft, modelDirectory: event.target.value, selectedModelPath: '' })}
            placeholder="Folder containing your .gguf model files" />
          <button className="secondary-button" onClick={browseModels}>Browse</button>
        </div>
        <p className="setting-help">For existing LM Studio downloads, select its models folder. Silo reads the files in place.</p>
      </section>

      <section className="settings-section future-settings">
        <h2>Feature preferences</h2>
        <p>These switches save your preferences; the services are not implemented in this build.</p>
        {preferences.map(([key, title]) => (
          <label className="preference-row" key={key}>
            <span>{title}</span>
            <input type="checkbox" checked={draft[key as PreferenceKey]}
              onChange={event => setDraft({ ...draft, [key]: event.target.checked })} />
          </label>
        ))}
      </section>
      {error && <p className="chat-error" role="alert">{error}</p>}
      <button className="primary-button save-settings" disabled={saving} onClick={save}>
        {saving ? 'Saving…' : 'Save settings'}
      </button>
    </div>
  );
}

export default Settings;
