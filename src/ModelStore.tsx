import { FormEvent, useEffect, useState } from 'react';
import {
  DownloadProgress,
  HubFile,
  HubModel,
  downloadHubModel,
  getDownloadProgress,
  getHubFiles,
  searchHubModels,
} from './config';
import './ModelStore.css';

interface Props {
  modelDirectory: string;
  onOpenSettings: () => void;
  onDownloaded: (path: string) => Promise<void>;
}

function formatSize(bytes: number): string {
  if (bytes >= 1024 ** 3) return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
  if (bytes >= 1024 ** 2) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024).toFixed(0)} KB`;
}

function ModelStore({ modelDirectory, onOpenSettings, onDownloaded }: Props) {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<HubModel[]>([]);
  const [repo, setRepo] = useState<string | null>(null);
  const [files, setFiles] = useState<HubFile[]>([]);
  const [progress, setProgress] = useState<DownloadProgress | null>(null);
  const [searching, setSearching] = useState(false);
  const [inspecting, setInspecting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    const refreshProgress = () => {
      getDownloadProgress()
        .then(value => { if (active) setProgress(value); })
        .catch((reason: unknown) => {
          if (active) setError(reason instanceof Error ? reason.message : String(reason));
        });
    };
    refreshProgress();
    const timer = window.setInterval(refreshProgress, 650);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, []);

  async function search(event: FormEvent) {
    event.preventDefault();
    setSearching(true);
    setError(null);
    setRepo(null);
    setFiles([]);
    try {
      setResults(await searchHubModels(query));
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
      setResults([]);
    } finally {
      setSearching(false);
    }
  }

  async function inspectModel(id: string) {
    setRepo(id);
    setInspecting(true);
    setFiles([]);
    setError(null);
    try {
      setFiles(await getHubFiles(id));
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
      setRepo(null);
    } finally {
      setInspecting(false);
    }
  }

  async function download(file: HubFile) {
    if (!repo || !modelDirectory) {
      setError('Choose your model folder in Settings before downloading.');
      return;
    }
    setError(null);
    try {
      const downloadedPath = await downloadHubModel(repo, file.path, modelDirectory);
      await onDownloaded(downloadedPath);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  const percentage = progress && progress.totalBytes > 0
    ? Math.min(100, (progress.downloadedBytes / progress.totalBytes) * 100)
    : 0;

  return (
    <div className="store-page">
      <div className="page-heading">
        <div><div className="eyebrow">HUGGING FACE</div><h1>Model store</h1></div>
        <button className="secondary-button" onClick={onOpenSettings}>Model folder</button>
      </div>
      <p className="store-description">Search public GGUF repositories, inspect quantized files, and download straight into your library.</p>
      <form className="store-search" onSubmit={search}>
        <input value={query} onChange={event => setQuery(event.target.value)} placeholder="Search models, e.g. Qwen Coder" />
        <button className="primary-button" disabled={searching || query.trim().length < 2}>
          {searching ? 'Searching…' : 'Search'}
        </button>
      </form>
      {!modelDirectory && <p className="store-notice">Set a model folder in Settings before downloading.</p>}
      <p className="store-notice">Only standalone GGUF chat models are shown. MTP drafts, projectors, adapters, and split shards are filtered out. Small chat models remain available.</p>
      {progress?.active && (
        <div className="download-progress">
          <div className="progress-copy"><strong>Downloading {progress.fileName}</strong><span>{formatSize(progress.downloadedBytes)} / {formatSize(progress.totalBytes)}</span></div>
          <div className="progress-track"><span style={{ width: `${percentage}%` }} /></div>
        </div>
      )}
      {progress?.complete && <p className="download-success">Download verified: {progress.fileName}</p>}
      {error && <p className="chat-error" role="alert">{error}</p>}

      <div className="store-columns">
        <section className="hub-results">
          <h2>Repositories</h2>
          {results.map(model => (
            <button className={repo === model.id ? 'hub-model selected' : 'hub-model'} key={model.id} onClick={() => inspectModel(model.id)}>
              <strong>{model.id}</strong>
              <span>{model.downloads.toLocaleString()} downloads · {model.likes.toLocaleString()} likes</span>
            </button>
          ))}
          {!results.length && <p className="store-empty">Search Hugging Face to browse GGUF models.</p>}
        </section>
        <section className="hub-files">
          <h2>{repo ? repo : 'Quant files'}</h2>
          {inspecting && <p className="store-empty">Inspecting repository…</p>}
          {!inspecting && repo && !files.length && <p className="store-empty">No loadable standalone chat-model GGUF files found. Auxiliary drafts, projectors, adapters, and split shards are hidden.</p>}
          {files.map(file => (
            <article className="hub-file" key={file.path}>
              <div className="file-details">
                <strong>{file.quantization}</strong>
                <span>{formatSize(file.sizeBytes)}</span>
                <small>{file.path}</small>
              </div>
              <button className="secondary-button compact" disabled={!file.sha256 || Boolean(progress?.active)}
                title={file.sha256 ? 'Download and verify SHA-256' : 'No SHA-256 metadata is available'}
                onClick={() => download(file)}>
                {progress?.active && progress.fileName === file.path ? `${percentage.toFixed(0)}%` : 'Download'}
              </button>
            </article>
          ))}
        </section>
      </div>
      <p className="store-footnote">Model files are hosted by Hugging Face. Check each repository’s license and terms before use.</p>
    </div>
  );
}

export default ModelStore;
