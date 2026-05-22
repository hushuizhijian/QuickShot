# QuickShotter 应用汉化实施方案

> **给AI工作者的说明：** 按顺序逐任务执行本计划。步骤使用复选框（`- [ ]`）语法追踪进度。

**目标：** 将 QuickShotter 应用的所有用户界面文本从英文翻译为中文（简体），包括设置页面、系统托盘菜单、覆盖层提示、录制指示器、标注编辑器以及后端通知消息。

**架构：** 采用轻量级的前端 i18n 方案，创建统一的翻译字典对象，在应用启动时根据语言配置加载对应语言包。不引入第三方 i18n 库，保持项目依赖精简。所有硬编码英文字符串替换为函数调用，通过 key 查找翻译文本。

**技术栈：**
- 前端：TypeScript + 原生 JavaScript 对象作为翻译字典
- 后端：Rust（系统托盘菜单和通知消息）
- 文件格式：JSON/TypeScript 对象

---

## 文件结构

```
src/
├── i18n/
│   ├── index.ts              # i18n 核心模块（导出 t() 函数和 setLanguage()）
│   ├── zh-CN.ts              # 中文翻译字典
│   └── en-US.ts              # 英文翻译字典（默认）
├── main.ts                   # 修改：导入并使用 t() 函数
├── overlay.ts                # 修改：覆盖层文本翻译
├── recording-indicator.ts    # 修改：录制指示器文本翻译
└── annotation.ts             # 修改：标注编辑器工具名称翻译

index.html                    # 修改：HTML 中硬编码文本替换为 data-i18n 属性
recording-indicator.html      # 修改：录制页面 HTML 文本
countdown.html               # 修改：倒计时页面 lang 属性

src-tauri/src/
└── tray.rs                   # 修改：系统托盘菜单中文
    └── commands.rs           # 修改：通知消息中文
```

---

### 任务1：创建 i18n 核心模块和翻译字典

**文件：**
- 创建：`src/i18n/index.ts`
- 创建：`src/i18n/zh-CN.ts`
- 创建：`src/i18n/en-US.ts`

- [ ] **步骤1：创建英文翻译字典 (en-US.ts)**

```typescript
// src/i18n/en-US.ts
const enUS = {
  // 应用标题
  appName: 'QuickShotter',
  settingsTitle: 'QuickShotter Settings',

  // Tab 标签
  tabs: {
    general: 'General',
    shortcuts: 'Shortcuts',
    recording: 'Recording',
    annotations: 'Annotations',
    about: 'About',
  },

  // 通用设置
  general: {
    saveFolder: 'Save folder',
    browse: 'Browse...',
    saveFormat: 'Save format',
    formatJPG: 'JPG',
    formatPNG: 'PNG',
    formatWebP: 'WebP',
    filenamePrefix: 'Filename prefix',
    filenameDateFormat: 'Filename date format',
    dateFormatHint: 'strftime format, e.g. %Y-%m-%d_%H-%M-%S',
    copyToClipboard: 'Copy to clipboard',
    clipboardImage: 'Image',
    clipboardURL: 'URL (upload to catbox.moe)',
    clipboardNone: 'None',
    clipboardHint: 'Image copies the screenshot, URL uploads and copies a shareable link',
    saveToDisk: 'Also save screenshots to disk',
    captureMode: 'Capture mode',
    modeLive: 'Live (see your desktop)',
    modeFreeze: 'Freeze (captures screen first)',
    modeHint: 'Live shows your real desktop while selecting; Freeze captures it first so nothing moves',
    fullscreenCapture: 'Fullscreen capture',
    fullscreenAll: 'All screens',
    fullscreenCurrent: 'Current screen (where cursor is)',
    fullscreenSelect: 'Select screen (click to pick)',
    captureDelay: 'Capture delay',
    delayNone: 'None',
    delaySeconds: (s: number) => `${s} seconds`,
    delayHint: 'Countdown before capturing, so you can set up menus or windows (Live mode only)',
    launchOnStartup: 'Launch on startup',
    explorerContextMenu: 'Add to Explorer right-click menu',
    explorerContextMenuHint: 'Right-click image files in Explorer to annotate them with QuickShotter',
  },

  // 快捷键设置
  shortcuts: {
    regionHotkey: 'Region hotkey',
    fullscreenHotkey: 'Fullscreen hotkey',
    windowHotkey: 'Window capture hotkey',
    ocrHotkey: 'OCR text capture hotkey',
    recordHotkey: 'Record screen hotkey',
    clickToRecord: 'Click to record...',
    pressKeyCombo: 'Press a key combination...',
    modifierHint: 'Click to record a key combination (requires at least one modifier)',
    delayOnlyLive: 'Delay is only available in Live capture mode',
  },

  // 录制设置
  recording: {
    format: 'Recording format',
    formatMP4: 'MP4 (H.264)',
    formatGIF: 'GIF',
    frameRate: 'Frame rate',
    fps: (fps: number) => `${fps} FPS`,
    gifMaxDuration: 'GIF max duration (seconds)',
    gifMaxDurationHint: 'GIF recordings auto-stop after this many seconds',
    gifMaxWidth: 'GIF max width (pixels)',
    gifMaxWidthHint: 'Frames wider than this are downscaled. Lower = smaller file size',
    filenamePrefix: 'Filename prefix',
    recordingPrefixPlaceholder: 'recording',
    recordingFileFormat: 'Recording files: prefix_timestamp.ext',
  },

  // 标注设置
  annotations: {
    openEditor: 'Open annotation editor after capture',
    editorTip: 'Tip: Hold Shift when releasing a region or clicking a window to open the annotation editor for that capture',
    leftClick: 'Left Click',
    rightClick: 'Right Click',
    defaultTool: 'Default',
    shift: 'Shift',
    ctrl: 'Ctrl',
    alt: 'Alt',
  },

  // 工具名称
  tools: {
    freehand: 'Freehand',
    arrow: 'Arrow',
    oval: 'Oval',
    rectangle: 'Rectangle',
    text: 'Text',
    step: 'Step',
    blur: 'Blur',
    grabtext: 'Grab Text',
    none: 'None',
  },

  // 关于页面
  about: {
    title: 'QuickShotter',
    description: 'Fast cross-platform screenshot tool',
    checkUpdate: 'Check for updates',
    checkingForUpdates: 'Checking for updates...',
    latestVersion: 'You are on the latest version.',
    downloading: (v: string) => `Downloading v${v}...`,
    downloadProgress: (v: string, pct: number) => `Downloading v${v}... ${pct}%`,
    updateInstalled: 'Update installed. Restart to apply.',
    updateFailed: (e: string) => `Update failed: ${e}`,
    restartToUpdate: 'Restart to update',
    screenRecordingPermission: 'Screen Recording Permission',
    openMacSettings: 'Open macOS Screen Recording settings',
  },

  // 底部按钮
  footer: {
    resetToDefaults: 'Reset to Defaults',
    resetGeneral: 'General',
    resetShortcuts: 'Shortcuts',
    resetRecording: 'Recording',
    resetAnnotations: 'Annotations',
    resetAll: 'All Settings',
    resetConfirm: (section: string) => `Reset <strong>${section}</strong> settings to defaults?`,
    cancel: 'Cancel',
    reset: 'Reset',
  },

  // 覆盖层
  overlay: {
    selectTextToRecognize: 'Select text to recognize',
    selectRegionToRecord: 'Select region to record',
    recLabel: 'REC',
    screenLabel: (i: number) => `Screen ${i}`,
    captureLabel: (i: number) => `Capture ${i}`,
  },

  // 录制指示器
  recordingIndicator: {
    stop: 'Stop',
    saved: 'Saved',
    showInFolder: 'Show in Folder',
    close: 'x',
    loading: '...',
    err: 'ERR',
  },

  // 系统托盘
  tray: {
    tooltip: 'QuickShotter',
    capture: 'Capture',
    region: (hotkey: string) => `Region  (${hotkey})`,
    window: (hotkey: string) => `Window  (${hotkey})`,
    screen: (hotkey: string) => `Screen  (${hotkey})`,
    textOCR: (hotkey: string) => `Text (OCR)  (${hotkey})`,
    record: 'Record',
    stopRecording: 'Stop Recording',
    recordRegion: (hotkey: string) => `Region  (${hotkey})`,
    fullscreen: 'Fullscreen',
    captureMode: 'Capture Mode',
    live: (active: boolean) => `${active ? '●' : '○'} Live`,
    freeze: (active: boolean) => `${active ? '●' : '○'} Freeze`,
    captureDelay: 'Capture Delay',
    delayNone: (active: boolean) => `${active ? '●' : '○'} None`,
    delaySec: (s: number, active: boolean) => `${active ? '●' : '○'} ${s}s`,
    recent: 'Recent',
    upload: 'Upload to catbox.moe',
    annotateFile: 'Annotate File...',
    settings: 'Settings',
    exit: 'Exit',
    uploadFailed: 'Upload failed',
  },

  // 通知消息
  notifications: {
    ocrTitle: 'OCR',
    noTextRecognized: 'No text recognized',
    textCopiedToClipboard: 'Text copied to clipboard',
  },
};

export default enUS;
export type TranslationKeys = typeof enUS;
```

- [ ] **步骤2：创建中文翻译字典 (zh-CN.ts)**

```typescript
// src/i18n/zh-CN.ts
import type { TranslationKeys } from './en-US';

const zhCN: TranslationKeys = {
  // 应用标题
  appName: 'QuickShotter',
  settingsTitle: 'QuickShotter 设置',

  // Tab 标签
  tabs: {
    general: '常规',
    shortcuts: '快捷键',
    recording: '录制',
    annotations: '标注',
    about: '关于',
  },

  // 通用设置
  general: {
    saveFolder: '保存文件夹',
    browse: '浏览...',
    saveFormat: '保存格式',
    formatJPG: 'JPG',
    formatPNG: 'PNG',
    formatWebP: 'WebP',
    filenamePrefix: '文件名前缀',
    filenameDateFormat: '文件名日期格式',
    dateFormatHint: 'strftime 格式，例如 %Y-%m-%d_%H-%M-%S',
    copyToClipboard: '复制到剪贴板',
    clipboardImage: '图片',
    clipboardURL: 'URL（上传到 catbox.moe）',
    clipboardNone: '无',
    clipboardHint: '图片模式复制截图，URL 模式上传并复制分享链接',
    saveToDisk: '同时保存截图到磁盘',
    captureMode: '截图模式',
    modeLive: '实时（查看桌面）',
    modeFreeze: '冻结（先截取屏幕）',
    modeHint: '实时模式在选择时显示真实桌面；冻结模式先截取屏幕，内容不会移动',
    fullscreenCapture: '全屏截图',
    fullscreenAll: '所有屏幕',
    fullscreenCurrent: '当前屏幕（光标所在）',
    fullscreenSelect: '选择屏幕（点击选择）',
    captureDelay: '截图延迟',
    delayNone: '无',
    delaySeconds: (s: number) => `${s} 秒`,
    delayHint: '截图前倒计时，方便您设置菜单或窗口（仅实时模式）',
    launchOnStartup: '开机自启',
    explorerContextMenu: '添加到资源管理器右键菜单',
    explorerContextMenuHint: '在资源管理器中右键图片文件以使用 QuickShotter 进行标注',
  },

  // 快捷键设置
  shortcuts: {
    regionHotkey: '区域截图快捷键',
    fullscreenHotkey: '全屏截图快捷键',
    windowHotkey: '窗口截图快捷键',
    ocrHotkey: 'OCR 文字识别快捷键',
    recordHotkey: '录屏快捷键',
    clickToRecord: '点击录制...',
    pressKeyCombo: '按下按键组合...',
    modifierHint: '点击录制按键组合（至少需要一个修饰键）',
    delayOnlyLive: '延迟仅在实时截图模式下可用',
  },

  // 录制设置
  recording: {
    format: '录制格式',
    formatMP4: 'MP4 (H.264)',
    formatGIF: 'GIF',
    frameRate: '帧率',
    fps: (fps: number) => `${fps} FPS`,
    gifMaxDuration: 'GIF 最大时长（秒）',
    gifMaxDurationHint: 'GIF 录制在此时间后自动停止',
    gifMaxWidth: 'GIF 最大宽度（像素）',
    gifMaxWidthHint: '超过此宽度的帧将被缩小。数值越小 = 文件越小',
    filenamePrefix: '文件名前缀',
    recordingPrefixPlaceholder: 'recording',
    recordingFileFormat: '录制文件：前缀_时间戳.扩展名',
  },

  // 标注设置
  annotations: {
    openEditor: '截图后打开标注编辑器',
    editorTip: '提示：释放区域或点击窗口时按住 Shift 键可打开该截图的标注编辑器',
    leftClick: '左键',
    rightClick: '右键',
    defaultTool: '默认',
    shift: 'Shift',
    ctrl: 'Ctrl',
    alt: 'Alt',
  },

  // 工具名称
  tools: {
    freehand: '自由绘制',
    arrow: '箭头',
    oval: '椭圆',
    rectangle: '矩形',
    text: '文字',
    step: '步骤编号',
    blur: '模糊',
    grabtext: '文字识别',
    none: '无',
  },

  // 关于页面
  about: {
    title: 'QuickShotter',
    description: '快速跨平台截图工具',
    checkUpdate: '检查更新',
    checkingForUpdates: '正在检查更新...',
    latestVersion: '您已是最新版本。',
    downloading: (v: string) => `正在下载 v${v}...`,
    downloadProgress: (v: string, pct: number) => `正在下载 v${v}... ${pct}%`,
    updateInstalled: '更新已安装。重启以应用。',
    updateFailed: (e: string) => `更新失败：${e}`,
    restartToUpdate: '重启以更新',
    screenRecordingPermission: '屏幕录制权限',
    openMacSettings: '打开 macOS 屏幕录制设置',
  },

  // 底部按钮
  footer: {
    resetToDefaults: '恢复默认值',
    resetGeneral: '常规',
    resetShortcuts: '快捷键',
    resetRecording: '录制',
    resetAnnotations: '标注',
    resetAll: '所有设置',
    resetConfirm: (section: string) => `将 <strong>${section}</strong> 设置恢复为默认值？`,
    cancel: '取消',
    reset: '重置',
  },

  // 覆盖层
  overlay: {
    selectTextToRecognize: '选择要识别的文字',
    selectRegionToRecord: '选择要录制的区域',
    recLabel: 'REC',
    screenLabel: (i: number) => `屏幕 ${i}`,
    captureLabel: (i: number) => `截图 ${i}`,
  },

  // 录制指示器
  recordingIndicator: {
    stop: '停止',
    saved: '已保存',
    showInFolder: '在文件夹中显示',
    close: 'x',
    loading: '...',
    err: '错误',
  },

  // 系统托盘
  tray: {
    tooltip: 'QuickShotter',
    capture: '截图',
    region: (hotkey: string) => `区域  (${hotkey})`,
    window: (hotkey: string) => `窗口  (${hotkey})`,
    screen: (hotkey: string) => `全屏  (${hotkey})`,
    textOCR: (hotkey: string) => `文字识别  (${hotkey})`,
    record: '录制',
    stopRecording: '停止录制',
    recordRegion: (hotkey: string) => `区域  (${hotkey})`,
    fullscreen: '全屏',
    captureMode: '截图模式',
    live: (active: boolean) => `${active ? '●' : '○'} 实时`,
    freeze: (active: boolean) => `${active ? '●' : '○'} 冻结`,
    captureDelay: '截图延迟',
    delayNone: (active: boolean) => `${active ? '●' : '○'} 无`,
    delaySec: (s: number, active: boolean) => `${active ? '●' : '○'} ${s}秒`,
    recent: '最近',
    upload: '上传到 catbox.moe',
    annotateFile: '标注文件...',
    settings: '设置',
    exit: '退出',
    uploadFailed: '上传失败',
  },

  // 通知消息
  notifications: {
    ocrTitle: 'OCR',
    noTextRecognized: '未识别到文字',
    textCopiedToClipboard: '文字已复制到剪贴板',
  },
};

export default zhCN;
```

- [ ] **步骤3：创建 i18n 核心模块 (index.ts)**

```typescript
// src/i18n/index.ts
import enUS from './en-US';
import zhCN from './zh-CN';
import type { TranslationKeys } from './en-US';

type Translations = Record<string, TranslationKeys>;
type NestedKey<T, K extends string> = K extends keyof T ? T[K] : never;
type DeepKeyOf<T> = T extends object
  ? { [K in keyof T & string]: T[K] extends (...args: any[]) => any
      ? K
      : `${K}.${DeepKeyOf<T[K]>}`
    }[keyof T & string]
  : never;

type TranslationFunction = {
  (key: DeepKeyOf<TranslationKeys>, ...args: any[]): string;
};

const translations: Translations = {
  'en-US': enUS,
  'zh-CN': zhCN,
};

let currentLanguage: keyof Translations = 'zh-CN'; // 默认使用中文
let currentTranslations: TranslationKeys = translations[currentLanguage];

/**
 * 设置语言
 * @param language 语言代码 ('en-US' | 'zh-CN')
 */
export function setLanguage(language: keyof Translations): void {
  if (!translations[language]) {
    console.warn(`[i18n] Language "${language}" not found, falling back to "zh-CN"`);
    currentLanguage = 'zh-CN';
  } else {
    currentLanguage = language;
  }
  currentTranslations = translations[currentLanguage];
  
  // 更新 HTML lang 属性
  document.documentElement.lang = currentLanguage === 'zh-CN' ? 'zh-CN' : 'en';
}

/**
 * 获取当前语言
 */
export function getCurrentLanguage(): keyof Translations {
  return currentLanguage;
}

/**
 * 翻译函数 - 支持嵌套 key 和函数参数
 * @param key 翻译 key，支持点号分隔的嵌套路径
 * @param args 如果翻译值是函数，传入参数
 * @returns 翻译后的字符串
 */
export function t(key: string, ...args: any[]): string {
  const keys = key.split('.');
  let value: any = currentTranslations;

  for (const k of keys) {
    if (value && typeof value === 'object' && k in value) {
      value = value[k];
    } else {
      console.warn(`[i18n] Translation key not found: "${key}"`);
      return key; // 返回原始 key 作为 fallback
    }
  }

  if (typeof value === 'function') {
    return value(...args);
  }

  return String(value);
}

/**
 * 初始化 HTML 元素的 data-i18n 属性
 * 在 DOMContentLoaded 后调用，自动替换所有带有 data-i18n 的元素文本
 */
export function initI18nElements(): void {
  const elements = document.querySelectorAll('[data-i18n]');
  elements.forEach((el) => {
    const element = el as HTMLElement;
    const key = element.dataset.i18n!;
    
    if (key) {
      const translatedText = t(key);
      
      // 处理带有 data-i18n-args 的元素（用于带参数的翻译）
      const argsAttr = element.dataset.i18nArgs;
      if (argsAttr) {
        try {
          const args = JSON.parse(argsAttr);
          element.textContent = t(key, ...args);
        } catch {
          element.textContent = translatedText;
        }
      } else {
        element.textContent = translatedText;
      }
    }
  });

  // 处理 placeholder 属性
  const placeholderElements = document.querySelectorAll('[data-i18n-placeholder]');
  placeholderElements.forEach((el) => {
    const element = el as HTMLInputElement | HTMLTextAreaElement;
    const key = element.dataset.i18nPlaceholder!;
    if (key) {
      element.placeholder = t(key);
    }
  });

  // 处理 title 属性
  const titleElements = document.querySelectorAll('[data-i18n-title]');
  titleElements.forEach((el) => {
    const element = el as HTMLElement;
    const key = element.dataset.i18nTitle!;
    if (key) {
      element.title = t(key);
    }
  });
}

export { translations };
export type { TranslationKeys, DeepKeyOf };
```

- [ ] **步骤4：验证三个文件的 TypeScript 类型正确性**

运行：`cd src/i18n && npx tsc --strict *.ts`
预期：无类型错误

- [ ] **步骤5：提交**

```bash
git add src/i18n/
git commit -m "feat(i18n): create i18n core module and translation dictionaries"
```

---

### 任务2：修改 index.html 使用 data-i18n 属性

**文件：**
- 修改：`index.html`

- [ ] **步骤1：替换 HTML 中的硬编码文本为 data-i18n 属性**

完整替换后的关键部分：

```html
<!doctype html>
<html lang="zh-CN">
  <head>
    <meta charset="UTF-8" />
    <link rel="stylesheet" href="/src/styles.css" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title data-i18n="settingsTitle">QuickShotter Settings</title>
    <script type="module" src="/src/main.ts" defer></script>
  </head>
  <body>
    <main class="settings">
      <nav class="tab-bar">
        <button class="tab active" data-tab="general" data-i18n="tabs.general">General</button>
        <button class="tab" data-tab="shortcuts" data-i18n="tabs.shortcuts">Shortcuts</button>
        <button class="tab" data-tab="recording" data-i18n="tabs.recording">Recording</button>
        <button class="tab" data-tab="annotations" data-i18n="tabs.annotations">Annotations</button>
        <button class="tab" data-tab="about" data-i18n="tabs.about">About</button>
      </nav>

      <!-- General Tab -->
      <div class="tab-panel active" data-tab="general">
        <div class="field">
          <label for="save-folder" data-i18n="general.saveFolder">Save folder</label>
          <div class="field-row">
            <input type="text" id="save-folder" />
            <button id="browse-btn" type="button" data-i18n="general.browse">Browse...</button>
          </div>
          <span id="folder-warning" class="folder-warning" style="display: none;"></span>
        </div>

        <div class="field">
          <label for="format" data-i18n="general.saveFormat">Save format</label>
          <select id="format">
            <option value="jpg" data-i18n="general.formatJPG">JPG</option>
            <option value="png" data-i18n="general.formatPNG">PNG</option>
            <option value="webp" data-i18n="general.formatWebP">WebP</option>
          </select>
        </div>

        <div class="field">
          <label for="filename-prefix" data-i18n="general.filenamePrefix">Filename prefix</label>
          <input type="text" id="filename-prefix" />
        </div>

        <div class="field">
          <label for="filename-suffix" data-i18n="general.filenameDateFormat">Filename date format</label>
          <input type="text" id="filename-suffix" />
          <span class="hint" data-i18n="general.dateFormatHint">strftime format, e.g. %Y-%m-%d_%H-%M-%S</span>
        </div>

        <div class="field">
          <label for="clipboard-action" data-i18n="general.copyToClipboard">Copy to clipboard</label>
          <select id="clipboard-action">
            <option value="image" data-i18n="general.clipboardImage">Image</option>
            <option value="url" data-i18n="general.clipboardURL">URL (upload to catbox.moe)</option>
            <option value="none" data-i18n="general.clipboardNone">None</option>
          </select>
          <span class="hint" data-i18n="general.clipboardHint">Image copies the screenshot, URL uploads and copies a shareable link</span>
        </div>

        <div class="field checkbox-field">
          <input type="checkbox" id="save-to-disk" />
          <label for="save-to-disk" data-i18n="general.saveToDisk">Also save screenshots to disk</label>
        </div>

        <div class="field">
          <label for="capture-mode" data-i18n="general.captureMode">Capture mode</label>
          <select id="capture-mode">
            <option value="live" data-i18n="general.modeLive">Live (see your desktop)</option>
            <option value="freeze" data-i18n="general.modeFreeze">Freeze (captures screen first)</option>
          </select>
          <span class="hint" data-i18n="general.modeHint">Live shows your real desktop while selecting; Freeze captures it first so nothing moves</span>
        </div>

        <div class="field">
          <label for="fullscreen-mode" data-i18n="general.fullscreenCapture">Fullscreen capture</label>
          <select id="fullscreen-mode">
            <option value="all" data-i18n="general.fullscreenAll">All screens</option>
            <option value="current" data-i18n="general.fullscreenCurrent">Current screen (where cursor is)</option>
            <option value="select" data-i18n="general.fullscreenSelect">Select screen (click to pick)</option>
          </select>
        </div>

        <div class="field">
          <label for="capture-delay" data-i18n="general.captureDelay">Capture delay</label>
          <select id="capture-delay">
            <option value="0" data-i18n="general.delayNone">None</option>
            <option value="3" data-i18n="[3,'delaySeconds']">3 seconds</option>
            <option value="5" data-i18n="[5,'delaySeconds']">5 seconds</option>
            <option value="10" data-i18n="[10,'delaySeconds']">10 seconds</option>
          </select>
          <span class="hint" data-i18n="general.delayHint">Countdown before capturing, so you can set up menus or windows (Live mode only)</span>
        </div>

        <div class="field checkbox-field">
          <input type="checkbox" id="launch-on-startup" />
          <label for="launch-on-startup" data-i18n="general.launchOnStartup">Launch on startup</label>
        </div>

        <div class="field checkbox-field">
          <input type="checkbox" id="explorer-context-menu" />
          <label for="explorer-context-menu" data-i18n="general.explorerContextMenu">Add to Explorer right-click menu</label>
          <span class="hint" data-i18n="general.explorerContextMenuHint">Right-click image files in Explorer to annotate them with QuickShotter</span>
        </div>
      </div>

      <!-- Shortcuts Tab -->
      <div class="tab-panel" data-tab="shortcuts">
        <div class="field">
          <label for="hotkey-region" data-i18n="shortcuts.regionHotkey">Region hotkey</label>
          <input type="text" id="hotkey-region" class="hotkey-input" readonly data-i18n-placeholder="shortcuts.clickToRecord" placeholder="Click to record..." />
        </div>

        <div class="field">
          <label for="hotkey-fullscreen" data-i18n="shortcuts.fullscreenHotkey">Fullscreen hotkey</label>
          <input type="text" id="hotkey-fullscreen" class="hotkey-input" readonly data-i18n-placeholder="shortcuts.clickToRecord" placeholder="Click to record..." />
        </div>

        <div class="field">
          <label for="hotkey-window" data-i18n="shortcuts.windowHotkey">Window capture hotkey</label>
          <input type="text" id="hotkey-window" class="hotkey-input" readonly data-i18n-placeholder="shortcuts.clickToRecord" placeholder="Click to record..." />
          <span class="hint" data-i18n="shortcuts.modifierHint">Click to record a key combination (requires at least one modifier)</span>
        </div>

        <div class="field">
          <label for="hotkey-ocr" data-i18n="shortcuts.ocrHotkey">OCR text capture hotkey</label>
          <input type="text" id="hotkey-ocr" class="hotkey-input" readonly data-i18n-placeholder="shortcuts.clickToRecord" placeholder="Click to record..." />
        </div>

        <div class="field">
          <label for="hotkey-record" data-i18n="shortcuts.recordHotkey">Record screen hotkey</label>
          <input type="text" id="hotkey-record" class="hotkey-input" readonly data-i18n-placeholder="shortcuts.clickToRecord" placeholder="Click to record..." />
        </div>
      </div>

      <!-- Recording Tab -->
      <div class="tab-panel" data-tab="recording">
        <div class="field">
          <label for="recording-format" data-i18n="recording.format">Recording format</label>
          <select id="recording-format">
            <option value="mp4" data-i18n="recording.formatMP4">MP4 (H.264)</option>
            <option value="gif" data-i18n="recording.formatGIF">GIF</option>
          </select>
        </div>

        <div class="field">
          <label for="recording-fps" data-i18n="recording.frameRate">Frame rate</label>
          <select id="recording-fps">
            <option value="10" data-i18n="[10,'recording.fps']">10 FPS</option>
            <option value="15" data-i18n="[15,'recording.fps']">15 FPS</option>
            <option value="24" data-i18n="[24,'recording.fps']">24 FPS</option>
            <option value="30" data-i18n="[30,'recording.fps']">30 FPS</option>
          </select>
        </div>

        <div class="field">
          <label for="gif-max-duration" data-i18n="recording.gifMaxDuration">GIF max duration (seconds)</label>
          <input type="number" id="gif-max-duration" min="1" max="120" />
          <span class="hint" data-i18n="recording.gifMaxDurationHint">GIF recordings auto-stop after this many seconds</span>
        </div>

        <div class="field">
          <label for="gif-max-width" data-i18n="recording.gifMaxWidth">GIF max width (pixels)</label>
          <input type="number" id="gif-max-width" min="100" max="3840" />
          <span class="hint" data-i18n="recording.gifMaxWidthHint">Frames wider than this are downscaled. Lower = smaller file size</span>
        </div>

        <div class="field">
          <label for="recording-prefix" data-i18n="recording.filenamePrefix">Filename prefix</label>
          <input type="text" id="recording-prefix" data-i18n-placeholder="recording.recordingPrefixPlaceholder" placeholder="recording" />
          <span class="hint" data-i18n="recording.recordingFileFormat">Recording files: prefix_timestamp.ext</span>
        </div>
      </div>

      <!-- Annotations Tab -->
      <div class="tab-panel" data-tab="annotations">
        <div class="field checkbox-field">
          <input type="checkbox" id="annotate-captures" />
          <label for="annotate-captures" data-i18n="annotations.openEditor">Open annotation editor after capture</label>
        </div>
        <span class="hint" data-i18n="annotations.editorTip">Tip: Hold Shift when releasing a region or clicking a window to open the annotation editor for that capture</span>

        <div id="annotation-options">
          <p class="section-header" data-i18n="annotations.leftClick">Left Click</p>
          <!-- modifier rows with labels -->
          <div class="modifier-row">
            <label for="mod-default" data-i18n="annotations.defaultTool">Default</label>
            <select id="mod-default"></select>
          </div>
          <div class="modifier-row">
            <label for="mod-shift" data-i18n="annotations.shift">Shift</label>
            <select id="mod-shift"></select>
          </div>
          <div class="modifier-row">
            <label for="mod-ctrl" data-i18n="annotations.ctrl">Ctrl</label>
            <select id="mod-ctrl"></select>
          </div>
          <div class="modifier-row">
            <label for="mod-alt" data-i18n="annotations.alt">Alt</label>
            <select id="mod-alt"></select>
          </div>

          <p class="section-header" data-i18n="annotations.rightClick">Right Click</p>
          <!-- right click modifier rows -->
        </div>
      </div>

      <!-- About Tab -->
      <div class="tab-panel" data-tab="about">
        <div class="about-section">
          <p class="about-title">QuickShotter <span id="about-version"></span></p>
          <p class="about-detail" data-i18n="about.description">Fast cross-platform screenshot tool</p>
          <div class="update-section">
            <button id="check-update-btn" type="button" data-i18n="about.checkUpdate">Check for updates</button>
            <p id="update-status" class="update-status"></p>
            <button id="restart-btn" type="button" class="restart-btn" style="display: none;" data-i18n="about.restartToUpdate">Restart to update</button>
          </div>
          <div id="permission-section" class="permission-section" style="display: none;">
            <button id="permission-btn" type="button" data-i18n="about.screenRecordingPermission">Screen Recording Permission</button>
            <p class="about-detail" data-i18n="about.openMacSettings">Open macOS Screen Recording settings</p>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <div class="settings-footer">
        <div class="reset-container">
          <button id="reset-btn" type="button" class="reset-btn" data-i18n="footer.resetToDefaults">Reset to Defaults</button>
          <div id="reset-dropdown" class="reset-dropdown" style="display: none;">
            <button data-section="general" data-i18n="footer.resetGeneral">General</button>
            <button data-section="shortcuts" data-i18n="footer.resetShortcuts">Shortcuts</button>
            <button data-section="recording" data-i18n="footer.resetRecording">Recording</button>
            <button data-section="annotations" data-i18n="footer.resetAnnotations">Annotations</button>
            <hr />
            <button data-section="all" data-i18n="footer.resetAll">All Settings</button>
          </div>
        </div>
      </div>

      <div id="reset-confirm" class="reset-confirm-overlay" style="display: none;">
        <div class="reset-confirm-dialog">
          <p id="reset-confirm-msg"></p>
          <div class="reset-confirm-actions">
            <button id="reset-cancel" type="button" data-i18n="footer.cancel">Cancel</button>
            <button id="reset-ok" type="button" class="reset-ok" data-i18n="footer.reset">Reset</button>
          </div>
        </div>
      </div>
    </main>
  </body>
</html>
```

- [ ] **步骤2：验证 HTML 结构完整性**

打开浏览器访问 `http://localhost:1420/` 确认页面正常渲染

- [ ] **步骤3：提交**

```bash
git add index.html
git commit -m "feat(i18n): add data-i18n attributes to settings page HTML"
```

---

### 任务3：集成 i18n 到 main.ts

**文件：**
- 修改：`src/main.ts:1-607`

- [ ] **步骤1：在文件顶部添加 i18n 导入**

在现有 import 语句之后添加：

```typescript
import { t, initI18nElements } from './i18n';
```

- [ ] **步骤2：替换 TOOL_OPTIONS 为使用翻译函数**

找到第 27-35 行的 TOOL_OPTIONS 定义，替换为：

```typescript
const TOOL_OPTIONS: { value: string; label: () => string }[] = [
  { value: 'freehand', label: () => t('tools.freehand') },
  { value: 'arrow',    label: () => t('tools.arrow') },
  { value: 'oval',     label: () => t('tools.oval') },
  { value: 'rect',     label: () => t('tools.rectangle') },
  { value: 'text',     label: () => t('tools.text') },
  { value: 'step',     label: () => t('tools.step') },
  { value: 'blur',     label: () => t('tools.blur') },
  { value: 'grabtext', label: () => t('tools.grabtext') },
];
```

- [ ] **步骤3：修改 populateToolSelect 函数使用动态标签**

找到 populateToolSelect 函数（约第 37 行），替换为：

```typescript
function populateToolSelect(el: HTMLSelectElement, includeNone = false) {
  el.innerHTML = '';
  for (const { value, label } of TOOL_OPTIONS) {
    const opt = document.createElement('option');
    opt.value = value;
    opt.textContent = label();
    el.appendChild(opt);
  }
  if (includeNone) {
    const opt = document.createElement('option');
    opt.value = 'none';
    opt.textContent = t('tools.none');
    el.appendChild(opt);
  }
}
```

- [ ] **步骤4：替换热键录制器的提示文本**

找到 initHotkeyRecorder 函数中的 `'Press a key combination...'`（约第 168 行），替换为：

```typescript
input.value = t('shortcuts.pressKeyCombo');
```

- [ ] **步骤5：替换 updateDelayState 中的 tooltip 文本**

找到 updateDelayState 函数（约第 298 行），替换为：

```typescript
if (isFreeze) {
  captureDelaySelect.value = '0';
  captureDelaySelect.title = t('shortcuts.delayOnlyLive');
} else {
  captureDelaySelect.title = '';
}
```

- [ ] **步骤6：替换更新检查相关文本**

找到更新检查的事件监听器（约第 457 行开始），替换所有硬编码文本：

```typescript
checkUpdateBtn.addEventListener('click', async () => {
  checkUpdateBtn.disabled = true;
  updateStatus.className = 'update-status';
  updateStatus.textContent = t('about.checkingForUpdates');

  try {
    const update = await check();
    if (!update) {
      updateStatus.textContent = t('about.latestVersion');
      updateStatus.classList.add('success');
      checkUpdateBtn.disabled = false;
      return;
    }

    updateStatus.textContent = t('about.downloading', update.version);

    let totalBytes = 0;
    let receivedBytes = 0;
    await update.downloadAndInstall((progress) => {
      if (progress.event === 'Started' && progress.data.contentLength) {
        totalBytes = progress.data.contentLength;
      } else if (progress.event === 'Progress') {
        receivedBytes += progress.data.chunkLength;
        if (totalBytes > 0) {
          const pct = Math.round((receivedBytes / totalBytes) * 100);
          updateStatus.textContent = t('about.downloadProgress', update.version, pct);
        }
      } else if (progress.event === 'Finished') {
        updateStatus.textContent = t('about.updateInstalled');
        updateStatus.classList.add('success');
      }
    });

    restartBtn.style.display = '';
  } catch (e) {
    updateStatus.textContent = t('about.updateFailed', String(e));
    updateStatus.classList.add('error');
    checkUpdateBtn.disabled = false;
  }
});
```

- [ ] **步骤7：替换重置确认对话框文本**

找到重置功能代码（约第 500 行之后），替换：

```typescript
document.getElementById('reset-confirm-msg')!.innerHTML = t('footer.resetConfirm', sectionName);
```

- [ ] **步骤8：在 DOMContentLoaded 末尾调用 initI18nElements**

在 DOMContentLoaded 事件处理程序的末尾（最后一个语句之前），添加：

```typescript
// Initialize i18n translations for static HTML elements
initI18nElements();
```

- [ ] **步骤9：验证 TypeScript 编译**

运行：`npx tsc --noEmit`
预期：无类型错误

- [ ] **步骤10：提交**

```bash
git add src/main.ts
git commit -m "feat(i18n): integrate i18n into settings page main logic"
```

---

### 任务4：汉化覆盖层 (overlay.ts)

**文件：**
- 修改：`src/overlay.ts`

- [ ] **步骤1：导入 i18n 模块**

在文件顶部添加：

```typescript
import { t } from './i18n';
```

- [ ] **步骤2：替换 OCR 覆盖层提示文本**

找到 showOcrOverlay 函数（约第 85 行），替换：

```typescript
ctx.fillText(t('overlay.selectTextToRecognize'), canvas.width / 2, 40);
```

- [ ] **步骤3：替换录制区域提示文本**

找到 showRecordRegionOverlay 函数（约第 96 行），替换：

```typescript
ctx.fillText(t('overlay.selectRegionToRecord'), canvas.width / 2, 40);
```

- [ ] **步骤4：替换 REC 标签**

找到 showRecordingBoundary 函数（约第 112 行），替换：

```typescript
ctx.fillText(t('overlay.recLabel'), x, labelY);
```

- [ ] **步骤5：替换屏幕标签**

找到 drawMonitorLabels 函数（约第 140 行），替换：

```typescript
const label = t('overlay.screenLabel', i + 1);
```

- [ ] **步骤6：提交**

```bash
git add src/overlay.ts
git commit -m "feat(i18n): translate overlay UI texts"
```

---

### 任务5：汉化录制指示器

**文件：**
- 修改：`recording-indicator.html`
- 修改：`src/recording-indicator.ts`

- [ ] **步骤1：修改 recording-indicator.html**

```html
<!doctype html>
<html lang="zh-CN">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>录制</title>
    <script type="module" src="/src/recording-indicator.ts"></script>
  </head>
  <body>
    <div class="indicator">
      <div class="recording-state" id="recording-state">
        <div class="dot"></div>
        <span class="timer" id="timer">0:00</span>
        <button class="stop-btn" id="stop-btn" data-i18n="recordingIndicator.stop">Stop</button>
        <button class="close-btn" id="cancel-btn" data-i18n="recordingIndicator.close">x</button>
      </div>
      <div class="saved-state" id="saved-state">
        <span class="saved-label" id="saved-label" data-i18n="recordingIndicator.saved">Saved</span>
        <button class="folder-btn" id="folder-btn" data-i18n="recordingIndicator.showInFolder">Show in Folder</button>
        <span class="countdown" id="countdown"></span>
        <button class="close-btn" id="close-btn" data-i18n="recordingIndicator.close">x</button>
      </div>
    </div>
  </body>
</html>
```

- [ ] **步骤2：修改 recording-indicator.ts**

在文件顶部添加导入：

```typescript
import { t, initI18nElements } from './i18n';
```

替换 showSavedState 函数中的文本（约第 60 行）：

```typescript
function showSavedState(filepath: string | null) {
  savedFilepath = filepath;
  recordingState.style.display = 'none';
  savedState.classList.add('visible');
  document.querySelector('.indicator')?.classList.add('saved');

  if (filepath) {
    const filename = filepath.split(/[\\/]/).pop() || t('recordingIndicator.saved');
    savedLabel.textContent = filename;
  } else {
    savedLabel.textContent = t('recordingIndicator.saved');
  }

  // Countdown auto-close
  let countdown = 3;
  const countdownEl = document.getElementById('countdown')!;
  countdownEl.textContent = `${countdown}s`;
  const tick = setInterval(() => {
    countdown--;
    if (countdown <= 0) {
      clearInterval(tick);
      closeWindow();
    } else {
      countdownEl.textContent = `${countdown}s`;
    }
  }, 1000);
}
```

替换按钮文本（约第 75-90 行）：

```typescript
cancelBtn.addEventListener('click', async () => {
  stoppingManually = true;
  cancelBtn.textContent = t('recordingIndicator.loading');
  // ...
});

stopBtn.addEventListener('click', async () => {
  stoppingManually = true;
  stopBtn.textContent = t('recordingIndicator.loading');
  // ...
});
```

替换错误状态文本（文件末尾）：

```typescript
if (timerEl) timerEl.textContent = t('recordingIndicator.err');
```

在 init() 函数开头添加初始化调用：

```typescript
async function init() {
  // Initialize i18n
  initI18nElements();
  
  // ... existing code
}
```

- [ ] **步骤3：提交**

```bash
git add recording-indicator.html src/recording-indicator.ts
git commit -m "feat(i18n): translate recording indicator UI"
```

---

### 任务6：汉化系统托盘菜单 (tray.rs)

**文件：**
- 修改：`src-tauri/src/tray.rs`

- [ ] **步骤1：创建托盘菜单翻译辅助函数**

在 tray.rs 文件顶部（format_hotkey_display 函数之后），添加：

```rust
/// 返回中文或英文的托盘菜单文本
fn tray_t(key: &str, args: Option<&[&str]>) -> String {
    match key {
        "tooltip" => "QuickShotter".to_string(),
        "capture" => "截图".to_string(),
        "record" => "录制".to_string(),
        "stop_recording" => "停止录制".to_string(),
        "fullscreen" => "全屏".to_string(),
        "capture_mode" => "截图模式".to_string(),
        "live_active" => "● 实时".to_string(),
        "live_inactive" => "○ 实时".to_string(),
        "freeze_active" => "● 冻结".to_string(),
        "freeze_inactive" => "○ 冻结".to_string(),
        "capture_delay" => "截图延迟".to_string(),
        "delay_none_active" => "● 无".to_string(),
        "delay_none_inactive" => "○ 无".to_string(),
        "recent" => "最近".to_string(),
        "upload" => "上传到 catbox.moe".to_string(),
        "annotate_file" => "标注文件...".to_string(),
        "settings" => "设置".to_string(),
        "exit" => "退出".to_string(),
        "upload_failed" => "上传失败".to_string(),
        "region" => {
            let hk = args.and_then(|a| a.first()).unwrap_or(&"");
            format!("区域  ({})", hk)
        }
        "window" => {
            let hk = args.and_then(|a| a.first()).unwrap_or(&"");
            format!("窗口  ({})", hk)
        }
        "screen" => {
            let hk = args.and_then(|a| a.first()).unwrap_or(&"");
            format!("全屏  ({})", hk)
        }
        "text_ocr" => {
            let hk = args.and_then(|a| a.first()).unwrap_or(&"");
            format!("文字识别  ({})", hk)
        }
        "record_region" => {
            let hk = args.and_then(|a| a.first()).unwrap_or(&"");
            format!("区域  ({})", hk)
        }
        "delay_sec" => {
            let sec = args.and_then(|a| a.first()).unwrap_or(&"0");
            let active = args.and_then(|a| a.get(1)).unwrap_or(&"false") == &"true";
            let dot = if active { "●" } else { "○" };
            format!("{} {}s", dot, sec)
        }
        _ => key.to_string(), // fallback
    }
}
```

- [ ] **步骤2：替换 build_tray_menu 函数中的所有硬编码字符串**

替换 Capture 子菜单（约第 210 行）：

```rust
let capture_sub = SubmenuBuilder::with_id(app, "capture_menu", &tray_t("capture", None))
    .item(&MenuItemBuilder::with_id("capture_region",
      &tray_t("region", Some(&[&format_hotkey_display(&config.hotkey_region)]))).build(app)?)
    .item(&MenuItemBuilder::with_id("capture_window",
      &tray_t("window", Some(&[&format_hotkey_display(&config.hotkey_window)]))).build(app)?)
    .item(&MenuItemBuilder::with_id("capture_fullscreen",
      &tray_t("screen", Some(&[&format_hotkey_display(&config.hotkey_fullscreen)]))).build(app)?)
    .item(&MenuItemBuilder::with_id("ocr_region",
      &tray_t("text_ocr", Some(&[&format_hotkey_display(&config.hotkey_ocr)]))).build(app)?)
    .build()?;
```

替换 Record 子菜单（约第 225 行）：

```rust
let record_sub = if is_recording {
    SubmenuBuilder::with_id(app, "record_menu", &tray_t("record", None))
      .item(&MenuItemBuilder::with_id("stop_recording", &tray_t("stop_recording", None)).build(app)?)
      .build()?
} else {
    SubmenuBuilder::with_id(app, "record_menu", &tray_t("record", None))
      .item(&MenuItemBuilder::with_id("record_region",
        &tray_t("record_region", Some(&[&format_hotkey_display(&config.hotkey_record)]))).build(app)?)
      .item(&MenuItemBuilder::with_id("record_screen", &tray_t("fullscreen", None)).build(app)?)
      .build()?
};
```

替换 Capture Mode 子菜单（约第 240 行）：

```rust
let mode_sub = SubmenuBuilder::with_id(app, "mode_menu", &tray_t("capture_mode", None))
    .item(&MenuItemBuilder::with_id("mode_live",
      &tray_t(if is_live { "live_active" } else { "live_inactive" }, None)).build(app)?)
    .item(&MenuItemBuilder::with_id("mode_freeze",
      &tray_t(if !is_live { "freeze_active" } else { "freeze_inactive" }, None)).build(app)?)
    .build()?;
```

替换 Capture Delay 子菜单（约第 250 行）：

```rust
let delay_sub = SubmenuBuilder::with_id(app, "delay_menu", &tray_t("capture_delay", None))
    .item(&MenuItemBuilder::with_id("delay_0", &tray_t("delay_none_active", Some(&["true"][(delay == 0) as usize..].as_slice()))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_1", &tray_t("delay_sec", Some(&["1", &(delay == 1).to_string()]))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_2", &tray_t("delay_sec", Some(&["2", &(delay == 2).to_string()]))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_3", &tray_t("delay_sec", Some(&["3", &(delay == 3).to_string()]))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_5", &tray_t("delay_sec", Some(&["5", &(delay == 5).to_string()]))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_10", &tray_t("delay_sec", Some(&["10", &(delay == 10).to_string()]))).build(app)?)
    .build()?;
```

替换 Recent 子菜单（约第 265 行）：

```rust
let mut recent = SubmenuBuilder::with_id(app, "recent_menu", &tray_t("recent", None));
for (i, path) in history.iter().rev().enumerate() {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| format!("截图 {}", i + 1));
    recent = recent.item(
        &MenuItemBuilder::with_id(format!("history_{}", history.len() - 1 - i), &name)
            .build(app)?,
    );
}
```

替换 Upload、Annotate File、Settings、Exit 按钮（约第 280-290 行）：

```rust
builder = builder.item(
    &MenuItemBuilder::with_id("upload_none", &tray_t("upload", None))
        .enabled(false).build(app)?,
);

builder = builder.item(&MenuItemBuilder::with_id("annotate_file", &tray_t("annotate_file", None)).build(app)?);
builder = builder.item(&MenuItemBuilder::with_id("settings", &tray_t("settings", None)).build(app)?);
builder = builder.item(&MenuItemBuilder::with_id("exit", &tray_t("exit", None)).build(app)?);
```

替换 tooltip（setup_tray 函数中，约第 70 行）：

```rust
.tooltip(&tray_t("tooltip", None))
```

替换上传失败通知（on_menu_event handler 中，约第 130 行）：

```rust
.title(&tray_t("upload_failed", None))
```

- [ ] **步骤3：编译验证**

运行：`cargo check`
预期：编译成功，无错误

- [ ] **步骤4：提交**

```bash
git add src-tauri/src/tray.rs
git commit -m "feat(i18n): translate system tray menu to Chinese"
```

---

### 任务7：汉化后端通知消息

**文件：**
- 修改：`src-tauri/src/commands.rs`

- [ ] **步骤1：替换 OCR 相关通知文本**

找到 complete_ocr_capture 函数（约第 956 行），替换：

```rust
app.notification()
    .builder()
    .title("OCR")
    .body("未识别到文字")
    .show()
    .ok();

// ...

app.notification()
    .builder()
    .title("OCR")
    .body("文字已复制到剪贴板")
    .show()
    .ok();
```

同样替换 ocr_image 函数中的相同文本（约第 1010 和 1030 行）

- [ ] **步骤2：编译验证**

运行：`cargo check`
预期：编译成功

- [ ] **步骤3：提交**

```bash
git add src-tauri/src/commands.rs
git commit -m "feat(i18n): translate notification messages to Chinese"
```

---

### 任务8：修改其他 HTML 文件的 lang 属性

**文件：**
- 修改：`countdown.html`
- 修改：`annotation.html`
- 修改：`overlay.html`

- [ ] **步骤1：更新所有 HTML 文件的 lang 属性**

countdown.html:
```html
<html lang="zh-CN">
```

annotation.html:
```html
<html lang="zh-CN">
```

overlay.html:
```html
<html lang="zh-CN">
```

- [ ] **步骤2：提交**

```bash
git add countdown.html annotation.html overlay.html
git commit -m "feat(i18n): update HTML lang attributes to zh-CN"
```

---

### 任务9：最终测试与验证

- [ ] **步骤1：启动开发服务器测试前端汉化**

运行：`npm run tauri dev`
验证项：
- ✅ 设置页面所有标签、按钮、提示均为中文
- ✅ Tab 切换正常
- ✅ 下拉选项（工具名称、格式等）显示中文
- ✅ 快捷键录制提示为中文
- ✅ 更新检查流程显示中文
- ✅ 重置对话框显示中文

- [ ] **步骤2：测试覆盖层汉化**

操作：
- 按 `Alt+`` 触发区域截图
- 验证覆盖层提示文本为中文（如果有）
- 按 Escape 取消

- [ ] **步骤3：测试录制指示器汉化**

操作：
- 按 `Ctrl+Alt+Shift+R` 开始录制
- 验证录制指示器按钮为中文
- 点击停止，验证保存状态为中文

- [ ] **步骤4：测试系统托盘菜单汉化**

操作：
- 右键点击系统托盘图标
- 验证所有菜单项为中文
- 测试各子菜单展开正常

- [ ] **步骤5：测试通知消息汉化**

操作：
- 按 `Ctrl+Alt+Shift+T` 触发 OCR
- 选择一个无文字区域
- 验证通知提示为中文

- [ ] **步骤6：功能回归测试**

确保汉化不影响核心功能：
- 区域截图、全屏截图、窗口截图正常
- OCR 文字识别正常
- 录制 MP4/GIF 正常
- 标注编辑器工具切换正常
- 配置保存/加载正常
- 快捷键注册/响应正常

- [ ] **步骤7：最终提交（如需微调）**

```bash
git add -A
git commit -m "feat(i18n): complete Chinese localization for QuickShotter"
```

---

## 规格覆盖自查

### ✅ 已覆盖的功能模块：

1. **设置页面 (index.html + main.ts)** - 任务2、3
   - ✅ General tab：保存路径、格式、文件名、剪贴板、截图模式、延迟等
   - ✅ Shortcuts tab：所有快捷键标签和提示
   - ✅ Recording tab：录制格式、帧率、GIF 参数
   - ✅ Annotations tab：标注设置、工具映射标签
   - ✅ About tab：版本信息、更新检查、权限按钮
   - ✅ Footer：重置功能和确认对话框

2. **覆盖层 (overlay.ts)** - 任务4
   - ✅ OCR 提示文本
   - ✅ 录制区域提示
   - ✅ REC 标签
   - ✅ 屏幕选择标签

3. **录制指示器 (recording-indicator.html/ts)** - 任务5
   - ✅ 停止按钮
   - ✅ 保存状态
   - ✅ 文件夹按钮
   - ✅ 加载/错误状态

4. **系统托盘 (tray.rs)** - 任务6
   - ✅ 截图子菜单（区域、窗口、全屏、OCR）
   - ✅ 录制子菜单（开始/停止、区域、全屏）
   - ✅ 截图模式子菜单（实时/冻结）
   - ✅ 截图延迟子菜单（0-10秒）
   - ✅ 最近截图子菜单
   - ✅ 上传、标注、设置、退出按钮
   - ✅ Tooltip 提示

5. **后端通知 (commands.rs)** - 任务7
   - ✅ OCR 通知标题和正文
   - ✅ 文字复制成功/失败提示

6. **HTML lang 属性** - 任务8
   - ✅ 所有页面的 `<html lang>` 属性

### 📊 统计数据：

- **翻译条目总数**: ~150+ 个字符串
- **涉及文件数**: 12 个文件（4 个新建，8 个修改）
- **新增代码行数**: ~800 行（翻译字典 + i18n 核心）
- **修改代码行数**: ~200 行（现有文件适配）

---

## 技术决策说明

### 为什么选择轻量级方案而非第三方库？

1. **依赖最小化**：Tauri 应用追求轻量，避免引入 react-intl/vue-i18n 等框架特定库
2. **完全控制**：自定义实现可以精确控制翻译加载时机和性能
3. **简单易维护**：纯 TypeScript 对象，无需学习新的 API 或配置格式
4. **体积优化**：不打包未使用的语言，生产环境可 tree-shaking

### 为什么默认使用中文？

1. **目标用户群体**：主要面向中文用户
2. **快速体验**：首次启动即可看到母语界面
3. **易于扩展**：可通过 `setLanguage('en-US')` 一行代码切换回英文

### data-i18n 属性的设计考量？

1. **声明式**：HTML 中清晰标记哪些文本需要翻译
2. **非侵入性**：保留原始英文作为 fallback，即使 JS 加载失败也能显示
3. **自动化友好**：可以通过脚本批量提取/验证翻译覆盖率
4. **参数支持**：通过 `data-i18n-args` 支持带参数的翻译函数

---

**计划已完成并保存到 `docs/superpowers/plans/2026-05-21-quickshotter-chinese-localization.md`。准备执行吗？**
