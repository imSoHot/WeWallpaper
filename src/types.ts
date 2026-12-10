export interface WallpaperItem {
  date: string;
  title: string;
  copyright: string;
  url: string;
  hd_url?: string | null;
  region?: string | null;
}

export interface LogoConfig {
  enabled: boolean;
  logo_path: string | null;
  x_ratio: number;
  y_ratio: number;
  width_ratio: number;
}

export interface ApplyOptions {
  wallpaper: WallpaperItem;
  logo: LogoConfig;
  set_desktop: boolean;
  set_lock_screen: boolean;
  output_path?: string | null;
}

export interface ApplyResult {
  output_path: string;
  width: number;
  height: number;
  applied_desktop: boolean;
  applied_lock_screen: boolean;
}

export interface AppSettings {
  logo: LogoConfig;
  sync_lock_screen: boolean;
  auto_start: boolean;
  auto_update: boolean;
  catalog_url: string;
}

export type WallpaperState = {
  items: WallpaperItem[];
  current: WallpaperItem | null;
  index: number;
  loading: boolean;
  error: string | null;
};
