/** What the workspace shows: one value that the sidebar and the shell share. */
export type Selection =
  /** The new evaluation screen, with the project it starts with (`null` is Unfiled). */
  | { kind: 'new'; projectId: number | null }
  | { kind: 'project'; id: number }
  | { kind: 'revision'; id: number; tab?: 'report' | 'compare' | 'chat' }
  | { kind: 'settings' };
