export interface ModelFile {
  name: string;
  url: string;
  sha256: string;
}
export interface ModelManifest {
  folder: string;
  files: ModelFile[];
}
export function sha256File(file: string): Promise<string>;
export function fetchModel(options: {
  manifest: ModelManifest;
  destination: string;
  fetchImpl?: typeof fetch;
  log?: (message: string) => void;
  attempts?: number;
  pauseMs?: number;
}): Promise<void>;
