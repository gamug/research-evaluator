import { useCallback, useEffect, useId, useRef, useState, type KeyboardEvent } from 'react';
import { CONFIRMATION_REQUIRED, confirmChat, hasConfirmedChat } from '../services/chatConsent';
import { askRevision, chatHistory, clearChat, type IndexState } from '../services/projects';
import IndexStatus from './IndexStatus';
import { SECTION_NAMES } from './sectionNames';

type Props = {
  revisionId: number;
  /** The revision's name, so the buttons of a list of revisions have distinct names. */
  subject: string;
  /**
   * Where the indexing of the revision stands; a question can only be asked once it is ready.
   * `null` when it could not be read, which is not the same as there being no text.
   */
  index: { state: IndexState; error: string | null } | null;
  onRetry: () => void;
  onAddText: () => void;
};

type Message =
  | { role: 'user'; text: string }
  | { role: 'assistant'; text: string; sources: string[]; saved?: boolean };

const nameOf = (section: string) => SECTION_NAMES[section] ?? section;

/** Why a question cannot be asked yet, with the action that fixes it. */
function Reason({ index, subject, onRetry, onAddText }: Omit<Props, 'revisionId'>) {
  if (index === null) {
    return (
      <p role="status" className="text-sm">
        Whether this revision can be asked about could not be read. Go back to the projects and open
        this one again.
      </p>
    );
  }
  if (index.state === 'none') {
    return (
      <div className="flex flex-col gap-2 text-sm">
        <p>
          <strong>No text stored.</strong> This revision was saved before its text was kept, so it
          cannot be asked about. Add the text from the file it was made from.
        </p>
        <IndexStatus
          state="none"
          error={null}
          onRetry={onRetry}
          onAddText={onAddText}
          subject={subject}
        />
      </div>
    );
  }
  if (index.state === 'failed') {
    return (
      <div className="flex flex-col gap-2 text-sm">
        {index.error && <p className="break-words">{index.error}</p>}
        <IndexStatus
          state="failed"
          error={index.error}
          onRetry={onRetry}
          onAddText={onAddText}
          subject={subject}
        />
      </div>
    );
  }
  return (
    <p role="status" className="text-sm">
      Indexing… the chat opens when the text is ready.
    </p>
  );
}

/**
 * A conversation about one revision. A question is answered from the pieces of that revision
 * that bear on it, and each answer names the sections it used.
 */
export default function RevisionChat({ revisionId, subject, index, onRetry, onAddText }: Props) {
  const [messages, setMessages] = useState<Message[]>([]);
  const [draft, setDraft] = useState('');
  const [busy, setBusy] = useState(false);
  // The question that failed and why, so it can be sent again as it was.
  const [failed, setFailed] = useState<{ question: string; reason: string } | null>(null);
  // The question waiting for the person to agree to send it, with what is sent.
  const [awaiting, setAwaiting] = useState<string | null>(null);
  // The earlier messages of the revision are read when the chat opens; nothing is asked before.
  const [loadState, setLoadState] = useState<'loading' | 'loaded' | 'failed'>('loading');
  const [loadError, setLoadError] = useState<string | null>(null);
  // Whether the person is being asked to confirm clearing the chat, and why a clearing failed.
  const [clearing, setClearing] = useState(false);
  const [clearError, setClearError] = useState<string | null>(null);
  const keep = useRef<HTMLButtonElement>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  const input = useRef<HTMLTextAreaElement>(null);
  const log = useRef<HTMLDivElement>(null);
  const end = useRef<HTMLDivElement>(null);
  const hintId = useId();
  const noticeId = useId();
  const clearId = useId();
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);
  /** The box takes the focus back; when it is off (the revision cannot be asked about), the conversation does. */
  const refocus = () => {
    const box = input.current;
    (box && !box.disabled ? box : log.current)?.focus();
  };

  const load = useCallback(() => {
    setLoadState('loading');
    setLoadError(null);
    chatHistory(revisionId)
      .then((stored) => {
        if (!mounted.current) return;
        setMessages(
          stored.map((m) =>
            m.role === 'user'
              ? { role: 'user' as const, text: m.content }
              : { role: 'assistant' as const, text: m.content, sources: m.sources },
          ),
        );
        setLoadState('loaded');
      })
      .catch((reason) => {
        if (!mounted.current) return;
        setLoadError(
          reason instanceof Error ? reason.message : 'The earlier messages could not be read.',
        );
        setLoadState('failed');
      });
  }, [revisionId]);
  useEffect(() => {
    load();
  }, [load]);
  useEffect(() => {
    end.current?.scrollIntoView?.({ block: 'end' });
  }, [messages, busy]);

  const ready = index?.state === 'ready';
  const question = draft.trim();
  const loaded = loadState === 'loaded';
  const canSend = ready && loaded && !busy && awaiting === null && !clearing && question.length > 0;

  /** Asks `text` and shows what comes of it. The question is already in the conversation. */
  async function run(text: string) {
    setFailed(null);
    setAwaiting(null);
    setBusy(true);
    try {
      // The backend answers a question the document has nothing on by itself, and refuses one
      // whose excerpts would be sent until the person has agreed; then the notice is shown.
      const answer = await askRevision(revisionId, text, hasConfirmedChat());
      if (mounted.current) {
        setMessages((now) => [
          ...now,
          {
            role: 'assistant',
            text: answer.answer,
            sources: answer.sources,
            saved: answer.saved,
          },
        ]);
      }
    } catch (reason) {
      if (!mounted.current) return;
      const message =
        reason instanceof Error ? reason.message : 'The question could not be answered.';
      if (message.startsWith(CONFIRMATION_REQUIRED) && !hasConfirmedChat()) setAwaiting(text);
      else setFailed({ question: text, reason: message });
    } finally {
      if (mounted.current) setBusy(false);
    }
  }

  function send() {
    if (!canSend) return;
    setDraft('');
    setMessages((now) => [...now, { role: 'user', text: question }]);
    void run(question);
  }

  const agree = () => {
    if (awaiting === null) return;
    confirmChat();
    // The notice goes away with its button, so the focus is given back to the box.
    input.current?.focus();
    void run(awaiting);
  };

  /** Nothing was sent: the question goes back to the box, out of the conversation. */
  const decline = () => {
    if (awaiting === null) return;
    setDraft(awaiting);
    setMessages((now) => {
      const last = now[now.length - 1];
      return last?.role === 'user' && last.text === awaiting ? now.slice(0, -1) : now;
    });
    setAwaiting(null);
    input.current?.focus();
  };

  useEffect(() => {
    if (awaiting !== null) cancel.current?.focus();
  }, [awaiting]);
  useEffect(() => {
    if (clearing) keep.current?.focus();
  }, [clearing]);

  /** Removes the stored chat, and the list with it only when that worked. */
  async function clear() {
    setClearing(false);
    setClearError(null);
    refocus();
    try {
      await clearChat(revisionId);
      if (mounted.current) {
        setMessages([]);
        setFailed(null);
      }
    } catch (reason) {
      if (mounted.current) {
        setClearError(reason instanceof Error ? reason.message : 'The chat could not be cleared.');
      }
    }
  }

  const onKey = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    // Enter sends; Shift+Enter adds a line; Enter that confirms a composed character does neither.
    if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault();
      send();
    }
  };

  return (
    <div className="flex flex-col gap-3">
      {!ready && <Reason index={index} subject={subject} onRetry={onRetry} onAddText={onAddText} />}
      {loadState === 'loading' && (
        <p role="status" className="text-sm">
          Loading earlier messages…
        </p>
      )}
      <div
        ref={log}
        tabIndex={-1}
        role="log"
        aria-label="Conversation"
        aria-busy={loadState === 'loading'}
        className="flex max-h-96 flex-col gap-2 overflow-y-auto rounded border p-2 text-sm"
      >
        {messages.length === 0 && ready && loaded && (
          <p className="text-muted-foreground">
            Ask about this revision. Answers come from the parts of it that bear on the question.
          </p>
        )}
        {messages.map((message, position) =>
          message.role === 'user' ? (
            <p key={position} className="self-end rounded bg-muted px-2 py-1">
              <span className="sr-only">You: </span>
              <span className="whitespace-pre-wrap break-words">{message.text}</span>
            </p>
          ) : (
            <div key={position} className="flex flex-col gap-1 self-start rounded border px-2 py-1">
              <p>
                <span className="sr-only">Answer: </span>
                <span className="whitespace-pre-wrap break-words">{message.text}</span>
              </p>
              {message.sources.length > 0 && (
                <p className="text-xs text-muted-foreground">
                  Sections used: {message.sources.map(nameOf).join(', ')}
                </p>
              )}
              {message.saved === false && (
                <p className="text-xs text-muted-foreground">
                  This answer could not be saved, so it will not be here when you reopen the
                  revision.
                </p>
              )}
            </div>
          ),
        )}
        {busy && <p role="status">Looking through the revision…</p>}
        <div ref={end} />
      </div>
      {loadState === 'failed' && (
        <div className="flex flex-col gap-1">
          <p role="alert" className="text-sm text-red-700">
            {loadError}
          </p>
          <button type="button" onClick={load} className="w-fit rounded border px-3 py-1 text-sm">
            Load again
          </button>
        </div>
      )}
      {clearError && (
        <p role="alert" className="text-sm text-red-700">
          {clearError}
        </p>
      )}
      {clearing && (
        <div
          role="alertdialog"
          aria-labelledby={clearId}
          onKeyDown={(event) => {
            if (event.key === 'Escape') {
              setClearing(false);
              refocus();
            }
          }}
          className="flex flex-col gap-2 rounded border p-3 text-sm"
        >
          <h4 id={clearId} className="font-medium">
            Clear the chat of this revision?
          </h4>
          <p>
            Every question and answer stored with this revision is deleted. This cannot be undone.
          </p>
          <div className="flex gap-3">
            <button
              ref={keep}
              type="button"
              onClick={() => {
                setClearing(false);
                refocus();
              }}
              className="rounded border px-3 py-1"
            >
              Keep the chat
            </button>
            <button
              type="button"
              onClick={() => void clear()}
              className="rounded bg-primary px-3 py-1 text-white"
            >
              Clear the chat
            </button>
          </div>
        </div>
      )}
      {awaiting !== null && (
        <div
          role="alertdialog"
          aria-labelledby={noticeId}
          onKeyDown={(event) => {
            if (event.key === 'Escape') decline();
          }}
          className="flex flex-col gap-2 rounded border p-3 text-sm"
        >
          <h4 id={noticeId} className="font-medium">
            Send this question to DeepSeek?
          </h4>
          <p className="break-words">
            Your question: <q className="whitespace-pre-wrap">{awaiting}</q>
          </p>
          <p>
            To answer it, the question and a few excerpts of this revision (only the parts that bear
            on it, never the whole file) are sent to DeepSeek. You are asked this once: until you
            close the application, questions about any revision are sent without asking again.
          </p>
          <div className="flex gap-3">
            <button
              ref={cancel}
              type="button"
              onClick={decline}
              className="rounded border px-3 py-1"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={agree}
              className="rounded bg-primary px-3 py-1 text-white"
            >
              Send to DeepSeek
            </button>
          </div>
        </div>
      )}
      {failed && (
        <div className="flex flex-col gap-1">
          <p role="alert" className="text-sm text-red-700">
            {failed.reason}
          </p>
          <button
            type="button"
            disabled={busy}
            onClick={() => void run(failed.question)}
            className="w-fit rounded border px-3 py-1 text-sm"
          >
            Retry
          </button>
        </div>
      )}
      <p id={hintId} className="text-xs text-muted-foreground">
        Enter sends. Shift+Enter adds a line.
      </p>
      <div className="flex items-end gap-2">
        <textarea
          ref={input}
          aria-label="Question"
          value={draft}
          disabled={!ready || !loaded}
          rows={2}
          placeholder={ready ? 'Ask a question about this revision' : undefined}
          aria-describedby={hintId}
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={onKey}
          className="flex-1 rounded border p-2 text-sm"
        />
        <button
          type="button"
          disabled={!canSend}
          onClick={send}
          className="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
        >
          Send
        </button>
      </div>
      {loaded && messages.length > 0 && !clearing && (
        <button
          type="button"
          disabled={busy || awaiting !== null}
          onClick={() => {
            setClearError(null);
            setClearing(true);
          }}
          className="w-fit rounded border px-3 py-1 text-sm disabled:opacity-50"
        >
          Clear chat
        </button>
      )}
    </div>
  );
}
