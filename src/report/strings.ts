import type { StepKey } from '../types/progress';

/** The words of the report in one language. The evaluation text itself comes from the model. */
export type ReportStrings = {
  title: string;
  evaluatedFile: string;
  date: string;
  overall: string;
  generatedBy: (provider: string) => string;
  cover: string;
  summary: string;
  metrics: string;
  matrix: string;
  assessments: string;
  opportunities: string;
  recommendation: string;
  radarTitle: string;
  radarNoScore: string;
  radarNotAvailable: string;
  outOf: (score: number) => string;
  metricLabels: {
    pages: string;
    words: string;
    sections: string;
    tables: string;
    figures: string;
    citations: string;
    references: string;
  };
  unknown: string;
  approximateValue: string;
  approximateNote: string;
  summaryScore: (overall: string) => string;
  strongest: (step: string, score: string) => string;
  weakest: (step: string, score: string) => string;
  excluded: (steps: string) => string;
  matrixText: {
    caption: string;
    step: string;
    weight: string;
    score: string;
    justification: string;
    notFound: string;
    noResult: string;
  };
  evidence: string;
  recommendations: string;
  priorities: { high: string; medium: string; low: string };
  noOpportunities: string;
  verdicts: { ready: string; minor: string; major: string; rework: string };
  disclaimer: (provider: string) => string;
  stepLabels: Record<StepKey, string>;
};

const en: ReportStrings = {
  title: 'Research evaluation report',
  evaluatedFile: 'Evaluated file',
  date: 'Date',
  overall: 'Overall score',
  generatedBy: (provider) => `Assessments written by ${provider}`,
  cover: 'Cover',
  summary: 'Executive summary',
  metrics: 'Metrics dashboard',
  matrix: 'Evaluation matrix',
  assessments: 'Detailed assessments',
  opportunities: 'Improvement opportunities by priority',
  recommendation: 'Final recommendation',
  radarTitle: 'Radar chart of the scores.',
  radarNoScore: 'no score',
  radarNotAvailable: 'n/a',
  outOf: (score) => `${score} of 5`,
  metricLabels: {
    pages: 'Pages',
    words: 'Words',
    sections: 'Sections',
    tables: 'Tables',
    figures: 'Figures',
    citations: 'Citations',
    references: 'References',
  },
  unknown: 'Unknown',
  approximateValue: 'approximate',
  approximateNote:
    'The document is a PDF: sections, tables, figures, citations and word counts are approximate.',
  summaryScore: (overall) => `The document scores ${overall} out of 5 overall.`,
  strongest: (step, score) => `Its strongest step is ${step} (${score} / 5).`,
  weakest: (step, score) => `Its weakest step is ${step} (${score} / 5).`,
  excluded: (steps) => `Not found in the document and left out of the score: ${steps}.`,
  matrixText: {
    caption: 'Score per step',
    step: 'Step',
    weight: 'Weight',
    score: 'Score',
    justification: 'Justification',
    notFound: 'Not found: left out of the score.',
    noResult: 'No result.',
  },
  evidence: 'Evidence from the document',
  recommendations: 'Recommendations',
  priorities: { high: 'High priority', medium: 'Medium priority', low: 'Low priority' },
  noOpportunities: 'The evaluation made no recommendations.',
  verdicts: {
    ready: 'The work is strong. Only minor polishing is suggested.',
    minor: 'The work is sound. Minor revisions are recommended before it is shared.',
    major: 'The work needs major revisions in the areas with the lowest scores.',
    rework: 'The work needs substantial rework before it can be considered complete.',
  },
  disclaimer: (provider) =>
    `This report is an automated assessment written by ${provider}; its scores are estimates to support a review, not a replacement for one.`,
  stepLabels: {
    problem: 'Problem',
    objectives: 'Objectives',
    literature: 'Literature review',
    methodology: 'Methodology',
    results: 'Results',
    conclusions: 'Conclusions',
    consistency: 'Consistency',
  },
};

const es: ReportStrings = {
  title: 'Informe de evaluación de investigación',
  evaluatedFile: 'Archivo evaluado',
  date: 'Fecha',
  overall: 'Puntuación global',
  generatedBy: (provider) => `Valoraciones redactadas por ${provider}`,
  cover: 'Portada',
  summary: 'Resumen ejecutivo',
  metrics: 'Panel de métricas',
  matrix: 'Matriz de evaluación',
  assessments: 'Valoraciones detalladas',
  opportunities: 'Oportunidades de mejora por prioridad',
  recommendation: 'Recomendación final',
  radarTitle: 'Gráfico de radar de las puntuaciones.',
  radarNoScore: 'sin puntuación',
  radarNotAvailable: 'n/d',
  outOf: (score) => `${score} de 5`,
  metricLabels: {
    pages: 'Páginas',
    words: 'Palabras',
    sections: 'Secciones',
    tables: 'Tablas',
    figures: 'Figuras',
    citations: 'Citas',
    references: 'Referencias',
  },
  unknown: 'Desconocido',
  approximateValue: 'aproximado',
  approximateNote:
    'El documento es un PDF: las secciones, tablas, figuras, citas y el recuento de palabras son aproximados.',
  summaryScore: (overall) => `El documento obtiene ${overall} sobre 5 en total.`,
  strongest: (step, score) => `Su paso más fuerte es ${step} (${score} / 5).`,
  weakest: (step, score) => `Su paso más débil es ${step} (${score} / 5).`,
  excluded: (steps) => `No se encontró en el documento y no cuenta en la puntuación: ${steps}.`,
  matrixText: {
    caption: 'Puntuación por paso',
    step: 'Paso',
    weight: 'Peso',
    score: 'Puntuación',
    justification: 'Justificación',
    notFound: 'No encontrada: no cuenta en la puntuación.',
    noResult: 'Sin resultado.',
  },
  evidence: 'Evidencia del documento',
  recommendations: 'Recomendaciones',
  priorities: { high: 'Prioridad alta', medium: 'Prioridad media', low: 'Prioridad baja' },
  noOpportunities: 'La evaluación no hizo recomendaciones.',
  verdicts: {
    ready: 'El trabajo es sólido. Solo se sugiere un pulido menor.',
    minor: 'El trabajo es correcto. Se recomiendan revisiones menores antes de compartirlo.',
    major: 'El trabajo necesita revisiones importantes en las áreas con menor puntuación.',
    rework: 'El trabajo necesita una reelaboración sustancial antes de darse por completo.',
  },
  disclaimer: (provider) =>
    `Este informe es una valoración automática redactada por ${provider}; las puntuaciones son estimaciones de apoyo a una revisión, no la sustituyen.`,
  stepLabels: {
    problem: 'Problema',
    objectives: 'Objetivos',
    literature: 'Revisión de literatura',
    methodology: 'Metodología',
    results: 'Resultados',
    conclusions: 'Conclusiones',
    consistency: 'Consistencia',
  },
};

/** The strings for a language code; anything but `es` is English. */
export function reportStrings(language: string): ReportStrings {
  return language === 'es' ? es : en;
}
