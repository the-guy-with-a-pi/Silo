import { FormEvent, useEffect, useRef, useState } from 'react';
import { ChatMessage, EngineStatus, HostTelemetry, LocalModel, sendChat } from './config';
import RuntimePanel from './RuntimePanel';
import './Chat.css';

interface Props {
  models: LocalModel[];
  selectedModel: LocalModel | null;
  status: EngineStatus;
  autoFitEnabled: boolean;
  telemetry: HostTelemetry | null;
  telemetryError: string | null;
  serverConfigured: boolean;
  onChooseModel: (path: string) => void;
  onStart: () => Promise<void>;
  onStop: () => Promise<void>;
  onOpenSettings: () => void;
  onOpenStore: () => void;
}

function Chat({
  models, selectedModel, status, autoFitEnabled, telemetry, telemetryError, serverConfigured,
  onChooseModel, onStart, onStop, onOpenSettings, onOpenStore,
}: Props) {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [input, setInput] = useState('');
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => endRef.current?.scrollIntoView({ behavior: 'smooth' }), [messages, sending]);

  async function submit(event: FormEvent) {
    event.preventDefault();
    const text = input.trim();
    if (!text || sending || !status.ready) return;
    const history: ChatMessage[] = [...messages, { role: 'user', content: text }];
    setMessages(history);
    setInput('');
    setSending(true);
    setError(null);
    try {
      const response = await sendChat(history);
      setMessages([...history, { role: 'assistant', content: response.content }]);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setSending(false);
    }
  }

  const setupNeeded = !selectedModel || !selectedModel.canLoad || !serverConfigured;
  return (
    <div className="chat-page">
      <div className="chat-toolbar">
        <div className="model-selector">
          <span>MODEL</span>
          <select value={selectedModel?.path ?? ''} onChange={event => onChooseModel(event.target.value)}>
            <option value="" disabled>Select a GGUF model</option>
            {models.map(model => (
              <option key={model.path} value={model.path} disabled={!model.canLoad}>
                {model.name}{model.canLoad ? '' : ' — auxiliary MTP weights'}
              </option>
            ))}
          </select>
        </div>
        {status.running ? (
          <button className="secondary-button compact" onClick={onStop}>Stop model</button>
        ) : (
          <button className="primary-button compact" disabled={setupNeeded} onClick={onStart}>Load model</button>
        )}
      </div>

      <div className="chat-workspace">
        <div className="chat-main">
          <div className="conversation">
            {messages.length === 0 ? (
              <div className="chat-welcome">
                <div className="welcome-orb">S</div>
                <h1>What are we working on?</h1>
                <p>Run a local model and start a private conversation.</p>
                {models.length === 0 ? (
                  <div className="engine-card">
                    <strong>No GGUF models found</strong>
                    <span>Download a model or choose an existing folder.</span>
                    <button className="primary-button" onClick={onOpenStore}>Browse model store</button>
                    <button className="secondary-button" onClick={onOpenSettings}>Model folder settings</button>
                  </div>
                ) : !selectedModel ? (
                  <div className="engine-card">
                    <strong>Choose a model</strong>
                    <span>Select a model from the menu above or your library.</span>
                  </div>
                ) : !selectedModel.canLoad ? (
                  <div className="engine-card model-warning-card">
                    <strong>This file is not a standalone chat model</strong>
                    <span>{selectedModel.unsupportedReason}</span>
                    <button className="primary-button" onClick={onOpenStore}>Find the main model</button>
                  </div>
                ) : !serverConfigured ? (
                  <div className="engine-card">
                    <strong>Bundled runtime unavailable</strong>
                    <span>Silo could not find its llama.cpp runtime.</span>
                    <button className="secondary-button" onClick={onOpenSettings}>Runtime settings</button>
                  </div>
                ) : !status.running ? (
                  <div className="engine-card">
                    <strong>{selectedModel.name}</strong>
                    <span>Load this local model to begin chatting.</span>
                    <button className="primary-button" onClick={onStart}>Load model</button>
                  </div>
                ) : (
                  <div className="engine-card">
                    <strong>Loading model…</strong>
                    <span>Large models can take a few minutes to load.</span>
                  </div>
                )}
                {status.message && <p className="chat-error" role="alert">{status.message}</p>}
              </div>
            ) : (
              <div className="message-list">
                {messages.map((message, index) => (
                  <article className={`message ${message.role}`} key={`${index}-${message.role}`}>
                    <div className="message-avatar">{message.role === 'user' ? 'YOU' : 'S'}</div>
                    <div className="message-body">
                      <span>{message.role === 'user' ? 'You' : selectedModel?.name ?? 'Silo'}</span>
                      <p>{message.content}</p>
                    </div>
                  </article>
                ))}
                {sending && <div className="thinking">Thinking…</div>}
                <div ref={endRef} />
              </div>
            )}
          </div>

          <div className="composer-area">
            {error && <p className="chat-error" role="alert">{error}</p>}
            {!status.ready && messages.length > 0 && <p className="chat-hint">The model must be running to send a message.</p>}
            <form className="composer" onSubmit={submit}>
              <textarea
                value={input}
                onChange={event => setInput(event.target.value)}
                placeholder={status.ready ? 'Message your local model…' : 'Load a model to start chatting'}
                disabled={!status.ready || sending}
                rows={2}
              />
              <button className="send-button" type="submit" disabled={!status.ready || sending || !input.trim()} aria-label="Send message">↑</button>
            </form>
            <div className="privacy-note">Your messages are sent only to the local model on this device.</div>
          </div>
        </div>
        <RuntimePanel status={status} autoFitEnabled={autoFitEnabled} telemetry={telemetry} telemetryError={telemetryError} />
      </div>
    </div>
  );
}

export default Chat;
