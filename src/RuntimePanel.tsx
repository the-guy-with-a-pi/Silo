import { EngineStatus, HostTelemetry } from './config';
import './RuntimePanel.css';

interface Props {
  status: EngineStatus;
  autoFitEnabled: boolean;
  telemetry: HostTelemetry | null;
  telemetryError: string | null;
}

function gibibytes(bytes: number | null | undefined): string {
  return bytes == null ? '—' : `${(bytes / 1024 ** 3).toFixed(1)} GB`;
}

function RuntimePanel({ status, autoFitEnabled, telemetry, telemetryError }: Props) {
  const usedMemory = telemetry?.systemMemoryTotalBytes != null && telemetry.systemMemoryFreeBytes != null
    ? telemetry.systemMemoryTotalBytes - telemetry.systemMemoryFreeBytes
    : null;
  const memoryPercent = usedMemory != null && telemetry?.systemMemoryTotalBytes
    ? Math.min(100, (usedMemory / telemetry.systemMemoryTotalBytes) * 100)
    : 0;

  return (
    <aside className="runtime-panel" aria-label="Live runtime information">
      <div className="runtime-heading">
        <div><div className="eyebrow">LIVE MONITOR</div><h2>Runtime</h2></div>
        <span className={status.ready ? 'runtime-dot ready' : 'runtime-dot'} />
      </div>
      <div className="runtime-state">{status.ready ? 'Model ready' : status.running ? 'Loading model' : 'Idle'}</div>

      <section className="runtime-section">
        <span className="runtime-label">ENGINE</span>
        <strong>{status.engine}</strong>
        <span>{status.backend ?? (status.running ? 'Detecting backend…' : 'Not running')}</span>
        {status.device && <small title={status.device}>{status.device}</small>}
      </section>

      <section className="runtime-section">
        <span className="runtime-label">MODEL</span>
        <strong title={status.model ?? undefined}>{status.model ?? 'No model loaded'}</strong>
        <span>{(status.running ? status.autoFit : autoFitEnabled) ? 'VRAM auto-fit enabled' : 'Manual memory settings'}</span>
      </section>

      <section className="runtime-section">
        <span className="runtime-label">LOCAL API</span>
        <strong>{status.running ? 'OpenAI-compatible' : 'Starts with model'}</strong>
        <span>127.0.0.1:9931 · localhost only</span>
      </section>

      <section className="runtime-metrics">
        <div className="runtime-metric">
          <span>Effective speed</span>
          <strong>{status.tokensPerSecond == null ? '—' : `${status.tokensPerSecond.toFixed(1)} tok/s`}</strong>
          <small>{!status.hasResponse ? 'After first reply' : status.completionTokens == null ? 'Usage unavailable' : `${status.completionTokens} reply tokens`}</small>
          {status.promptTokens != null && <small>{status.promptTokens} prompt tokens</small>}
        </div>
        <div className="runtime-metric">
          <span>System VRAM used</span>
          <strong>{gibibytes(telemetry?.gpuMemoryUsedBytes)}</strong>
          <small>All display adapters</small>
        </div>
      </section>

      <section className="runtime-section">
        <div className="memory-heading"><span className="runtime-label">SYSTEM RAM</span><strong>{gibibytes(usedMemory)}</strong></div>
        <div className="memory-track"><span style={{ width: `${memoryPercent}%` }} /></div>
        <span>{telemetry?.systemMemoryTotalBytes == null ? 'Unavailable' : `${gibibytes(telemetry.systemMemoryFreeBytes)} free of ${gibibytes(telemetry.systemMemoryTotalBytes)}`}</span>
      </section>

      <section className="runtime-section">
        <span className="runtime-label">LARGE-MODEL ROUTE</span>
        <strong>llama.cpp auto-fit</strong>
        <span>AirLLM fallback is not installed; it cannot load GGUF files.</span>
      </section>

      <section className="runtime-section temperature-row">
        <span className="runtime-label">GPU TEMPERATURE</span>
        <strong>{telemetry?.gpuTemperatureCelsius == null ? 'Unavailable' : `${telemetry.gpuTemperatureCelsius.toFixed(0)} °C`}</strong>
      </section>
      {(telemetryError || status.deviceWarning || status.message) && (
        <p className="runtime-note">{telemetryError ?? status.deviceWarning ?? status.message}</p>
      )}
      {telemetry?.note && <p className="runtime-note">{telemetry.note}</p>}
      <p className="runtime-footnote">Speed is completion tokens divided by total reply time, including prompt processing.</p>
    </aside>
  );
}

export default RuntimePanel;
