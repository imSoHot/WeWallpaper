import { DEFAULT_LOGO } from "./constants";
import type { AppSettings, ApplyResult, WallpaperItem } from "./types";

/**
 * 浏览器预览模式下的 Mock 桥。
 *
 * 仅用于 `npm run dev` / `vite preview` 且没有 Tauri 后端时，让界面可以独立预览与调样式。
 * 真实运行（`npm run tauri dev`）时不会走到这里 —— 见 `runtime.ts`。
 */
const MOCK_ITEMS: WallpaperItem[] = [
  {
    date: "2026-12-10",
    title: "黎明时分的黇鹿，柴郡，英格兰",
    copyright: "© Ben Hall/Nature Picture Library",
    url: "https://cn.bing.com/th?id=OHR.CheshireDeer_ZH-CN4262413621_UHD.jpg",
    hd_url: null,
    region: "zh-cn",
  },
  {
    date: "2026-12-09",
    title: "阿波罗神庙，锡德古城，安塔利亚，土耳其",
    copyright: "© ozgurdonmaz/Getty Images",
    url: "https://cn.bing.com/th?id=OHR.TempleApollo_ZH-CN4760088491_UHD.jpg",
    hd_url: null,
    region: "zh-cn",
  },
  {
    date: "2026-12-08",
    title: "北极光下白雪覆盖的森林，莱维，拉普兰，芬兰",
    copyright: "© Roberto Moiola/Getty Images",
    url: "https://cn.bing.com/th?id=OHR.LaplandTree_ZH-CN4766952241_UHD.jpg",
    hd_url: null,
    region: "zh-cn",
  },
  {
    date: "2026-12-07",
    title: "喀纳斯冬日雪景，新疆，中国",
    copyright: "© HuanPhoto/Shutterstock",
    url: "https://cn.bing.com/th?id=OHR.DaxueY26_ZH-CN4028726564_UHD.jpg",
    hd_url: null,
    region: "zh-cn",
  },
  {
    date: "2023-02-15",
    title: "河马妈妈和宝宝，乔贝国家公园，博茨瓦纳",
    copyright: "© jacobeukman/Getty Images",
    url: "https://cn.bing.com/th?id=OHR.HippoDayChobe_ZH-CN2883647954_UHD.jpg",
    hd_url: null,
    region: "zh-cn",
  },
];

const DEMO_LOGO_SVG = [
  '<svg xmlns="http://www.w3.org/2000/svg" width="600" height="120" viewBox="0 0 600 120">',
  '<text x="8" y="88" font-family="Segoe UI, Arial, sans-serif" font-size="86"',
  ' font-weight="600" letter-spacing="8" fill="#ffffff">WELLEAST</text>',
  "</svg>",
].join("");

const DEMO_LOGO_URL = `data:image/svg+xml;base64,${window.btoa(DEMO_LOGO_SVG)}`;

const MOCK_SETTINGS: AppSettings = {
  logo: { ...DEFAULT_LOGO, logo_path: "demo" },
  sync_lock_screen: false,
  auto_start: false,
  auto_update: true,
  catalog_url: "https://bing.wdbyte.com/images.json（浏览器 Mock）",
};

const MOCK_APPLY_RESULT: ApplyResult = {
  output_path: "浏览器预览模式：未写入文件",
  width: 3840,
  height: 2160,
  applied_desktop: false,
  applied_lock_screen: false,
};

export function mockInvoke(command: string, args: Record<string, unknown>): unknown {
  switch (command) {
    case "get_wallpapers": {
      const limit = args.limit;
      return typeof limit === "number" ? MOCK_ITEMS.slice(0, limit) : MOCK_ITEMS;
    }
    case "load_settings":
      return MOCK_SETTINGS;
    case "save_settings":
      return undefined;
    case "get_auto_start":
      return false;
    case "set_auto_start":
      return Boolean(args.enabled);
    case "read_logo_data_url":
      return DEMO_LOGO_URL;
    case "ensure_default_logo":
      return "demo";
    case "save_and_apply_wallpaper":
      return MOCK_APPLY_RESULT;
    case "quick_switch_now":
      return MOCK_APPLY_RESULT;
    default:
      throw new Error(`浏览器预览模式未实现命令：${command}`);
  }
}
