import { LocalModel } from './config';
import './Models.css';

interface Props {
  models: LocalModel[];
  modelDirectory: string;
  selectedPath: string;
  onChoose: (path: string) => void;
  onOpenSettings: () => void;
}

function formatSize(bytes: number): string {
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
}

function Models({ models, modelDirectory, selectedPath, onChoose, onOpenSettings }: Props) {
  return (
    <div className="library-page">
      <div className="page-heading">
        <div><div className="eyebrow">YOUR LIBRARY</div><h1>Models</h1></div>
        <button className="secondary-button" onClick={onOpenSettings}>Change folder</button>
      </div>
      <p className="library-path">{modelDirectory || 'Choose a folder to find your GGUF models.'}</p>
      {models.length ? (
        <div className="model-list">
          {models.map(model => (
            <article className="model-card" key={model.path}>
              <div className="model-icon">GGUF</div>
              <div className="model-details">
                <strong>{model.name}</strong>
                <span>{formatSize(model.sizeBytes)}</span>
                {!model.canLoad && <span className="model-warning">{model.unsupportedReason}</span>}
                <small>{model.path}</small>
              </div>
              <button className={selectedPath === model.path ? 'secondary-button compact selected' : 'primary-button compact'}
                disabled={!model.canLoad}
                onClick={() => onChoose(model.path)}>
                {!model.canLoad ? 'Auxiliary only' : selectedPath === model.path ? 'Selected' : 'Use in chat'}
              </button>
            </article>
          ))}
        </div>
      ) : (
        <div className="empty-library">
          <div className="empty-icon">+</div>
          <h2>No GGUF models found</h2>
          <p>Choose the folder that contains your existing .gguf model files. Silo scans subfolders too.</p>
          <button className="primary-button" onClick={onOpenSettings}>Choose model folder</button>
        </div>
      )}
    </div>
  );
}

export default Models;
