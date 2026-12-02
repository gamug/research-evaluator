const TRACEABILITY = /\[FR-\d{3}\]\[WI-\d{3}\]\[TASK-\d{3}\]$/;

export default {
  extends: ['@commitlint/config-conventional'],
  plugins: [
    {
      rules: {
        'traceability-suffix': ({ header }) => [
          TRACEABILITY.test(header),
          'the subject must end with the suffix [FR-xxx][WI-xxx][TASK-xxx]',
        ],
      },
    },
  ],
  rules: {
    'traceability-suffix': [2, 'always'],
    'header-max-length': [2, 'always', 120],
  },
};
