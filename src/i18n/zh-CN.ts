// src/i18n/zh-CN.ts
import type { TranslationKeys } from './en-US';

const zhCN: TranslationKeys = {
  // 应用标题
  appName: '胡氏屏保',
  settingsTitle: '胡氏屏保 设置',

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
    explorerContextMenuHint: '在资源管理器中右键图片文件以使用 胡氏屏保 进行标注',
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
    crop: '裁剪',
    step: '步骤编号',
    blur: '模糊',
    grabtext: '文字识别',
    none: '无',
  },

  // 批注工具栏
  annotation: {
    freehandHint: '自由绘制（默认拖拽）',
    arrowHint: '箭头（Shift+拖拽）',
    ovalHint: '椭圆（Ctrl+拖拽）',
    rectHint: '矩形（Alt+拖拽）',
    textHint: '文字（Alt+点击）',
    cropHint: '裁剪',
    blurHint: '模糊区域',
    stepHint: '步骤编号（点击放置）',
    grabtextHint: '文字识别 (OCR)',
    arrowStyleFilled: '实心',
    arrowStyleHollow: '空心',
    arrowStyleDouble: '双线',
    colorHint: '标注颜色',
    widthLabel: '宽:',
    fontSizeLabel: '字号:',
    undo: '撤销',
    redo: '重做',
    undoHint: '撤销 (Ctrl+Z)',
    redoHint: '重做 (Ctrl+Shift+Z)',
    save: '保存',
    saveHint: '保存 (Enter)',
    cancel: '取消',
    cancelHint: '取消 (Escape)',
    cropHintText: '拖动选择裁剪区域，然后应用',
    apply: '应用',
    textPlaceholder: '输入文本...',
  },

  // 关于页面
  about: {
    title: '胡氏屏保',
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
    tooltip: '胡氏屏保',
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
