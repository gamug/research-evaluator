import { invoke } from '@tauri-apps/api/core';
import { emit } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import type { EvaluationPayload } from '../types/evaluation';
import Report from './Report';

type ReportData = { payload: EvaluationPayload; file_name: string | null; provider: string };

/** The hidden window that the PDF export prints: it loads the data, draws the report and says so. */
export default function ReportPage() {
  const [data, setData] = useState<ReportData | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<ReportData>('get_report_data')
      .then(setData)
      .catch((reason: unknown) => {
        setError(typeof reason === 'string' ? reason : 'The report could not be loaded.');
      });
  }, []);

  // Tell the backend once the report is on the page, so it prints a finished page.
  useEffect(() => {
    if (!data) return;
    let cancelled = false;
    const frame = requestAnimationFrame(() => {
      void document.fonts.ready.then(() => {
        if (!cancelled) void emit('report://ready');
      });
    });
    return () => {
      cancelled = true;
      cancelAnimationFrame(frame);
    };
  }, [data]);

  if (error) return <p role="alert">{error}</p>;
  if (!data) return null;
  document.title = data.payload.language === 'es' ? 'Informe de evaluación' : 'Evaluation report';
  return (
    <Report
      payload={data.payload}
      fileName={data.file_name}
      provider={data.provider}
      generatedOn={new Date().toLocaleDateString(data.payload.language === 'es' ? 'es' : 'en')}
    />
  );
}
