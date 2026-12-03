import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import { STEPS, type ProgressEvent, type StepKey, type StepStatus } from '../types/progress';

export const PROGRESS_EVENT = 'evaluation://progress';

export type StepStatuses = Partial<Record<StepKey, StepStatus>>;

const known = (step: string): step is StepKey => (STEPS as readonly string[]).includes(step);

/**
 * The status of each step, from the backend's progress events. A step that has not been
 * announced has no status. Events for unknown steps are ignored.
 */
export function useEvaluationProgress(): StepStatuses {
  const [statuses, setStatuses] = useState<StepStatuses>({});

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listen<ProgressEvent>(PROGRESS_EVENT, (event) => {
      const { step, status } = event.payload;
      if (active && known(step)) setStatuses((current) => ({ ...current, [step]: status }));
    })
      .then((stop) => {
        // The component may have gone before the listener was ready.
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {});
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return statuses;
}
