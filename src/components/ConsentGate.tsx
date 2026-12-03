import { useEffect, useState, type ReactNode } from 'react';
import { acceptConsent, consentAccepted } from '../services/consent';
import ConsentDialog from './ConsentDialog';

type State = 'checking' | 'needed' | 'accepted' | 'failed';

/** Renders its children only after the user has accepted the first-run notice. */
export default function ConsentGate({ children }: { children: ReactNode }) {
  const [state, setState] = useState<State>('checking');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    consentAccepted()
      .then((accepted) => {
        if (active) setState(accepted ? 'accepted' : 'needed');
      })
      .catch((reason: unknown) => {
        if (!active) return;
        setError(reason instanceof Error ? reason.message : 'The consent state could not be read.');
        setState('failed');
      });
    return () => {
      active = false;
    };
  }, []);

  async function accept() {
    setBusy(true);
    setError(null);
    try {
      await acceptConsent();
      setState('accepted');
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : 'The consent could not be saved.');
    } finally {
      setBusy(false);
    }
  }

  if (state === 'accepted') return <>{children}</>;
  if (state === 'checking') return null;
  if (state === 'failed') {
    return (
      <p role="alert" className="p-8 text-sm text-red-700">
        {error}
      </p>
    );
  }
  return <ConsentDialog onAccept={accept} busy={busy} error={error} />;
}
