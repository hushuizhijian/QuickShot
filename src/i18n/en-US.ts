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
    crop: 'Crop',
    step: 'Step',
    blur: 'Blur',
    grabtext: 'Grab Text',
    none: 'None',
  },

  // 批注工具栏
  annotation: {
    freehandHint: 'Freehand (default drag)',
    arrowHint: 'Arrow (Shift+drag)',
    ovalHint: 'Oval (Ctrl+drag)',
    rectHint: 'Rectangle (Alt+drag)',
    textHint: 'Text (Alt+click)',
    cropHint: 'Crop',
    blurHint: 'Blur region',
    stepHint: 'Step numbering (click to place)',
    grabtextHint: 'Grab text (OCR)',
    arrowStyleFilled: 'Filled',
    arrowStyleHollow: 'Hollow',
    arrowStyleDouble: 'Double',
    colorHint: 'Annotation color',
    widthLabel: 'W:',
    fontSizeLabel: 'Pt:',
    undo: 'Undo',
    redo: 'Redo',
    undoHint: 'Undo (Ctrl+Z)',
    redoHint: 'Redo (Ctrl+Shift+Z)',
    save: 'Save',
    saveHint: 'Save (Enter)',
    cancel: 'Cancel',
    cancelHint: 'Cancel (Escape)',
    cropHintText: 'Drag to select crop area, then apply',
    apply: 'Apply',
    textPlaceholder: 'Type text...',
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
