type Props = {
  onAccept: () => void;
  busy: boolean;
  error: string | null;
};

/** The first-run notice. Evaluation stays blocked until the user accepts it. */
export default function ConsentDialog({ onAccept, busy, error }: Props) {
  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="consent-title"
      className="mx-auto flex min-h-screen max-w-xl flex-col justify-center gap-4 p-8"
    >
      <h2 id="consent-title" className="text-xl font-semibold tracking-tight">
        Before you evaluate a document
      </h2>
      <p className="text-sm">
        To evaluate a document, its document text is sent to DeepSeek, a third-party service,
        section by section. Reading the file, finding the sections and computing the metrics happen
        on this computer.
      </p>
      <p className="text-sm">
        Do not use confidential or unpublished work unless your institution allows sending it to
        DeepSeek. The API key stays in Windows Credential Manager.
      </p>
      <button
        type="button"
        disabled={busy}
        onClick={onAccept}
        className="self-start rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-60"
      >
        I understand and accept
      </button>
      {error && (
        <p role="alert" className="text-sm text-red-700">
          {error}
        </p>
      )}
    </div>
  );
}
