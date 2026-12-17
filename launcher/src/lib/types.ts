/** Mirrors of the Rust structs. */
export type Theme = 'dark' | 'light';

export interface Settings {
  language: string;
  theme: Theme;
  accent: string;
  background_image: string | null;
  data_dir: string | null;
  default_min_mem_mb: number;
  default_max_mem_mb: number;
}

export interface SystemInfo {
  total_memory_mb: number;
  os: string;
  data_dir: string;
}

export interface AppError {
  code: string;
  message: string;
}
