// Tauri 后端命令模块 - 处理所有前端调用
use image::RgbaImage;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::capture;
use crate::config;
use crate::error::AppError;
use crate::hotkeys;
use crate::overlay;
use crate::state::{AppState, LockRecover};
use crate::tray;
use crate::window_capture;

/// 截图结果数据传输对象 - 返回给前端的截图结果
#[derive(serde::Serialize)]
pub struct CaptureResultDto {
  pub filepath: Option<String>,       // 保存的文件路径
  pub copied_to_clipboard: bool,      // 是否已复制到剪贴板
}

/// 批注工具配置 - 修饰键对应的工具映射
#[derive(serde::Serialize)]
pub struct AnnotationConfigDto {
  pub shift_tool: String,
  pub ctrl_tool: String,
  pub alt_tool: String,
  pub default_tool: String,
  pub right_default_tool: String,
  pub right_shift_tool: String,
  pub right_ctrl_tool: String,
  pub right_alt_tool: String,
}

/// 获取截图延迟模式（live/freeze/window）- 让前端知道当前使用哪种模式
#[tauri::command]
pub fn get_capture_delay(app: AppHandle) -> u32 {
  let delay = app.state::<Mutex<AppState>>().lock_or_recover().config.capture_delay;
  eprintln!("[delay] get_capture_delay called, returning {delay}");
  delay
}

/// 临时注销所有全局快捷键（录制新快捷键时使用）
#[tauri::command]
pub fn suspend_hotkeys(app: AppHandle) {
  hotkeys::unregister_all(&app);
}

/// 重新注册全局快捷键（录制完成后恢复）
#[tauri::command]
pub fn resume_hotkeys(app: AppHandle) {
  hotkeys::register_hotkeys(&app).ok();
}

/// 获取当前 overlay 模式（region/window/ocr 等）
#[tauri::command]
pub fn get_overlay_mode(app: AppHandle) -> String {
  app.state::<Mutex<AppState>>().lock_or_recover().overlay_mode.clone()
}

/// 获取虚拟桌面原点坐标 - 用于前端将绝对屏幕坐标转换为 overlay 本地坐标
#[tauri::command]
pub fn get_overlay_origin() -> Result<(i32, i32), AppError> {
  let bounds = capture::get_desktop_bounds()?;
  Ok((bounds.x, bounds.y))
}

// -- 共享截图完成处理 --

/// 完成截图处理：复制到剪贴板、保存到磁盘、更新历史、刷新托盘、发送通知
/// 所有截图路径都会调用此函数，避免重复代码
fn finalize_capture(app: &AppHandle, img: &RgbaImage) -> Result<CaptureResultDto, AppError> {
  finalize_capture_with_toggle(app, img, false)
}

/// 类似 finalize_capture，但 toggle_save 会反转配置的 save_to_disk 设置
/// Alt 键按下时切换：如果保存关闭，Alt 强制保存；如果开启，Alt 跳过保存
fn finalize_capture_with_toggle(app: &AppHandle, img: &RgbaImage, toggle_save: bool) -> Result<CaptureResultDto, AppError> {
  let mut config = app.state::<Mutex<AppState>>().lock_or_recover().config.clone();

  // Alt modifier toggles save-to-disk for this capture only
  if toggle_save {
    config.save_to_disk = !config.save_to_disk;
  }

  // Clipboard copy is synchronous — user needs to paste immediately.
  let t_fin = std::time::Instant::now();
  let clipboard_action = config.clipboard_action.clone();
  let copied = if clipboard_action == "image" {
    capture::copy_to_clipboard(img)?;
    eprintln!("[timing] clipboard copy ({}x{}): {:?}", img.width(), img.height(), t_fin.elapsed());
    true
  } else {
    false
  };

  // Disk save + upload run in the background — no reason to block the return.
  // Pre-generate the filepath so we can return it immediately and update history.
  let filepath = if config.save_to_disk {
    capture::reserve_filepath(&config)?
  } else {
    None
  };
  let filepath_str = filepath.as_ref().map(|p: &PathBuf| p.to_string_lossy().to_string());

  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    // Always store in-memory for upload (even when not saving to disk)
    let name = filepath.as_ref()
      .and_then(|p| p.file_name())
      .map(|n| n.to_string_lossy().to_string())
      .unwrap_or_else(|| {
        let now = chrono::Local::now();
        format!("capture_{}.png", now.format("%H-%M-%S"))
      });
    state.add_to_image_history(name, img.clone());
    if let Some(ref path) = filepath {
      state.add_to_history(path.clone());
      state.last_saved_path = Some(path.clone());
    }
  }

  // Fire off background work: disk save, upload, tray refresh, notification
  let img_bg = img.clone();
  let app_bg = app.clone();
  let filepath_bg = filepath.clone();
  std::thread::spawn(move || {
    // Save to disk
    if let Some(ref path) = filepath_bg {
      let t_save = std::time::Instant::now();
      if let Err(e) = capture::write_image_to_path(&img_bg, path, &config) {
        eprintln!("Background save failed: {e}");
      } else {
        eprintln!("[timing] disk save ({} format): {:?}", config.format, t_save.elapsed());
      }
    }

    // Upload if clipboard_action is "url" (catbox upload disabled)
    if clipboard_action == "url" {
      eprintln!("Upload to catbox.moe is disabled (module removed)");
    }

    tray::refresh_tray_menu(&app_bg);
  });

  Ok(CaptureResultDto {
    filepath: filepath_str,
    copied_to_clipboard: copied,
  })
}


/// 准备延迟截图：保存参数、关闭 overlay、打开倒计时窗口
/// 倒计时窗口自行驱动定时器，完成后调用 execute_delayed_capture
#[tauri::command]
pub async fn prepare_delayed_capture(
  app: AppHandle,
  params: serde_json::Value,
  pos_x: f64,
  pos_y: f64,
  sel_x: Option<f64>,
  sel_y: Option<f64>,
  sel_w: Option<f64>,
  sel_h: Option<f64>,
) -> Result<(), AppError> {
  // Save capture params
  app.state::<Mutex<AppState>>().lock_or_recover().delayed_capture = Some(params);

  // Close the overlay so the user can interact with their desktop
  overlay::close_overlay(&app);

  // Clean up any leftover countdown window from a previous capture
  if let Some(w) = app.get_webview_window("countdown") {
    w.destroy().ok();
  }

  // Brief pause for overlay to de-render
  let _ = tauri::async_runtime::spawn_blocking(|| {
    std::thread::sleep(std::time::Duration::from_millis(50));
  }).await;

  // Register a temporary global ESC shortcut to cancel the countdown.
  {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
    let esc: Shortcut = "Escape".parse().unwrap();
    let app2 = app.clone();
    app.global_shortcut().on_shortcut(esc, move |_app, _shortcut, _event| {
      cancel_delayed_capture(app2.clone());
    }).ok();
  }

  // Windows: overlay sends physical coords that need conversion via the coords module
  let (cx, cy, cw, ch) = {
    use crate::coords::{self, ScreenPoint, ScreenSize};
    let countdown_phys = ScreenPoint { x: pos_x, y: pos_y };
    let countdown_size = ScreenSize { w: 80.0, h: 80.0 };
    let (countdown_phys, countdown_size) = coords::clamp_to_monitor(
      countdown_phys, countdown_size, countdown_phys, &app,
    );
    let (cx, cy) = coords::to_tauri_pos(countdown_phys, &app);
    let (cw, ch) = coords::to_tauri_size(countdown_size, countdown_phys, &app);
    (cx, cy, cw, ch)
  };

  use tauri::{WebviewUrl, WebviewWindowBuilder};
  WebviewWindowBuilder::new(&app, "countdown", WebviewUrl::App("countdown.html".into()))
    .title("Countdown")
    .transparent(true)
    .decorations(false)
    .shadow(false)
    .always_on_top(true)
    .resizable(false)
    .inner_size(cw, ch)
    .position(cx, cy)
    .skip_taskbar(true)
    .build()
    .map_err(|e| AppError::Capture(format!("Failed to open countdown: {e}")))?;

  // Selection border
  eprintln!("[delay] sel_x={:?} sel_y={:?} sel_w={:?} sel_h={:?}", sel_x, sel_y, sel_w, sel_h);
  if let (Some(sx), Some(sy), Some(sw), Some(sh)) = (sel_x, sel_y, sel_w, sel_h) {
    if sw > 0.0 && sh > 0.0 {
      let pad = 3.0;

      // Windows: 需要坐标转换
      let (bx, by, bw, bh) = {
        use crate::coords::{self, ScreenPoint, ScreenSize};
        let border_pos = ScreenPoint { x: sx - pad, y: sy - pad };
        let border_size = ScreenSize { w: sw + pad * 2.0, h: sh + pad * 2.0 };
        let sel_center = ScreenPoint { x: sx + sw / 2.0, y: sy + sh / 2.0 };
        let (bp, bs) = coords::clamp_to_monitor(border_pos, border_size, sel_center, &app);
        let (bx, by) = coords::to_tauri_pos(bp, &app);
        let (bw, bh) = coords::to_tauri_size(bs, bp, &app);
        (bx, by, bw, bh)
      };

      eprintln!("[delay] border pos=({bx},{by}) size=({bw}x{bh})");
      match WebviewWindowBuilder::new(&app, "delay-border", WebviewUrl::App("delay-border.html".into()))
        .title("Selection")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .resizable(false)
        .inner_size(bw, bh)
        .position(bx, by)
        .skip_taskbar(true)
        .build()
      {
        Ok(_) => eprintln!("[delay] border window created"),
        Err(e) => eprintln!("[delay] border window FAILED: {e}"),
      }
    }
  }

  Ok(())
}

/// 从 Rust 运行捕获延迟（用于 live 模式，daemon 处理鼠标输入）
/// 显示倒计时 + 选择边框，等待延迟完成，然后清理
/// 返回 Ok(()) 表示延迟完成，Err 表示已取消
pub async fn run_capture_delay(
  app: &AppHandle,
  delay_secs: u32,
  x1: i32, y1: i32, x2: i32, y2: i32,
) -> Result<(), AppError> {
  use tauri::{WebviewUrl, WebviewWindowBuilder};

  // Windows: daemon 发送物理像素，Tauri 期望逻辑坐标
  let scale = {
    if let Ok(Some(mon)) = app.primary_monitor() {
      mon.scale_factor()
    } else {
      1.0
    }
  };

  let lx1 = x1.min(x2) as f64 / scale;
  let ly1 = y1.min(y2) as f64 / scale;
  let lw = (x1.max(x2) - x1.min(x2)) as f64 / scale;
  let lh = (y1.max(y2) - y1.min(y2)) as f64 / scale;

  // Countdown bubble: position above the selection
  // inner_size is in logical pixels (matches CSS pixels), so don't scale the size.
  // Only positions need conversion from physical to logical.
  let countdown_size = 80.0;
  let pad = 8.0;
  let cx = lx1;
  let mut cy = ly1 - countdown_size - pad;
  if cy < 0.0 {
    let below = ly1 + lh + pad;
    cy = if below + countdown_size <= 10000.0 { below } else { pad };
  }

  eprintln!("[delay] countdown pos=({cx},{cy}) size={countdown_size} scale={scale}");
  WebviewWindowBuilder::new(app, "countdown", WebviewUrl::App("countdown.html".into()))
    .title("Countdown")
    .transparent(true)
    .decorations(false)
    .shadow(false)
    .always_on_top(true)
    .resizable(false)
    .inner_size(countdown_size, countdown_size)
    .position(cx, cy)
    .skip_taskbar(true)
    .build()
    .map_err(|e| AppError::Capture(format!("Failed to open countdown: {e}")))?;

  // Selection border (padding is in logical pixels for the CSS border width)
  let bpad = 3.0;
  let (bx, by, bw, bh) = (lx1 - bpad, ly1 - bpad, lw + bpad * 2.0, lh + bpad * 2.0);
  eprintln!("[delay] border pos=({bx},{by}) size=({bw}x{bh})");
  match WebviewWindowBuilder::new(app, "delay-border", WebviewUrl::App("delay-border.html".into()))
    .title("Selection")
    .transparent(true)
    .decorations(false)
    .shadow(false)
    .always_on_top(true)
    .resizable(false)
    .inner_size(bw, bh)
    .position(bx, by)
    .skip_taskbar(true)
    .build()
  {
    Ok(_) => eprintln!("[delay] border window created"),
    Err(e) => eprintln!("[delay] border window FAILED: {e}"),
  }

  // Register temporary ESC shortcut to cancel
  {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
    let esc: Shortcut = "Escape".parse().unwrap();
    let app2 = app.clone();
    app.global_shortcut().on_shortcut(esc, move |_app, _shortcut, _event| {
      cancel_delayed_capture(app2.clone());
    }).ok();
  }

  // Wait for the countdown (the countdown.html JS drives its own timer
  // and calls execute_delayed_capture when done, but we also need to wait here)
  let _ = tauri::async_runtime::spawn_blocking(move || {
    std::thread::sleep(std::time::Duration::from_secs(delay_secs as u64));
  }).await;

  // Check if cancelled during wait
  let cancelled = app.get_webview_window("countdown").is_none();

  // Clean up countdown + border
  if let Some(w) = app.get_webview_window("countdown") {
    w.hide().ok();
    w.destroy().ok();
  }
  if let Some(w) = app.get_webview_window("delay-border") {
    w.hide().ok();
    w.destroy().ok();
  }

  // Wait for windows to de-render
  let _ = tauri::async_runtime::spawn_blocking(|| {
    std::thread::sleep(std::time::Duration::from_millis(50));
  }).await;

  // Unregister ESC, re-register hotkeys
  {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    if let Ok(esc) = "Escape".parse::<tauri_plugin_global_shortcut::Shortcut>() {
      app.global_shortcut().unregister(esc).ok();
    }
    crate::hotkeys::register_hotkeys(app).ok();
  }

  if cancelled {
    Err(AppError::Capture("Delay cancelled".to_string()))
  } else {
    eprintln!("[delay] delay complete, capturing");
    Ok(())
  }
}

/// 取消延迟截图（例如用户在倒计时期间按 ESC）
#[tauri::command]
pub fn cancel_delayed_capture(app: AppHandle) {
  app.state::<Mutex<AppState>>().lock_or_recover().delayed_capture = None;
  if let Some(w) = app.get_webview_window("countdown") {
    w.hide().ok();
    w.destroy().ok();
  }
  if let Some(w) = app.get_webview_window("delay-border") {
    w.hide().ok();
    w.destroy().ok();
  }
  // Unregister ESC and re-register all hotkeys on a deferred task
  // (can't safely unregister_all from inside a shortcut handler)
  let app2 = app.clone();
  tauri::async_runtime::spawn(async move {
    // Small delay to let the current shortcut handler finish
    let _ = tauri::async_runtime::spawn_blocking(|| {
      std::thread::sleep(std::time::Duration::from_millis(50));
    }).await;
    crate::hotkeys::unregister_all(&app2);
    if let Err(e) = crate::hotkeys::register_hotkeys(&app2) {
      eprintln!("hotkey re-register failed: {e}");
    }
  });
}

/// 执行延迟截图 - 使用之前保存的参数，由倒计时窗口调用
#[tauri::command]
pub async fn execute_delayed_capture(app: AppHandle) -> Result<(), AppError> {
  // Hide countdown and border windows, wait for de-render, then destroy.
  // hide() is instant and skips the Windows close animation.
  if let Some(w) = app.get_webview_window("countdown") {
    w.hide().ok();
  }
  if let Some(w) = app.get_webview_window("delay-border") {
    w.hide().ok();
  }
  // Wait for windows to fully disappear from screen
  let _ = tauri::async_runtime::spawn_blocking(|| {
    std::thread::sleep(std::time::Duration::from_millis(50));
  }).await;
  // Now destroy (after screenshot area is clear)
  if let Some(w) = app.get_webview_window("countdown") {
    w.destroy().ok();
  }
  if let Some(w) = app.get_webview_window("delay-border") {
    w.destroy().ok();
  }
  // Unregister the temporary ESC shortcut
  {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    if let Ok(esc) = "Escape".parse::<tauri_plugin_global_shortcut::Shortcut>() {
      app.global_shortcut().unregister(esc).ok();
    }
  }

  let params = app.state::<Mutex<AppState>>().lock_or_recover().delayed_capture.take();
  let params = match params {
    Some(p) => p,
    None => return Ok(()),
  };

  let mode = params["mode"].as_str().unwrap_or("");

  match mode {
    "region" => {
      let x1 = params["x1"].as_u64().unwrap_or(0) as u32;
      let y1 = params["y1"].as_u64().unwrap_or(0) as u32;
      let x2 = params["x2"].as_u64().unwrap_or(0) as u32;
      let y2 = params["y2"].as_u64().unwrap_or(0) as u32;
      let force_annotate = params["forceAnnotate"].as_bool().unwrap_or(false);
      let toggle_save = params["toggleSave"].as_bool().unwrap_or(false);
      complete_region_capture(app, x1, y1, x2, y2, Some(force_annotate), Some(toggle_save)).await?;
    }
    "window" => {
      let left = params["left"].as_i64().unwrap_or(0) as i32;
      let top = params["top"].as_i64().unwrap_or(0) as i32;
      let right = params["right"].as_i64().unwrap_or(0) as i32;
      let bottom = params["bottom"].as_i64().unwrap_or(0) as i32;
      let force_annotate = params["forceAnnotate"].as_bool().unwrap_or(false);
      let toggle_save = params["toggleSave"].as_bool().unwrap_or(false);
      complete_window_capture(app, left, top, right, bottom, Some(force_annotate), Some(toggle_save)).await?;
    }
    "fullscreen" => {
      do_fullscreen_capture(&app).await?;
    }
    "ocr" => {
      let x1 = params["x1"].as_u64().unwrap_or(0) as u32;
      let y1 = params["y1"].as_u64().unwrap_or(0) as u32;
      let x2 = params["x2"].as_u64().unwrap_or(0) as u32;
      let y2 = params["y2"].as_u64().unwrap_or(0) as u32;
      complete_ocr_capture(app, x1, y1, x2, y2).await?;
    }
    "select_screen" => {
      let idx = params["monitorIndex"].as_u64().unwrap_or(0) as usize;
      complete_select_screen_capture(app, idx).await?;
    }
    _ => {}
  }

  Ok(())
}

/// 延迟截图入口点 - 快捷键和托盘处理程序使用
/// 集中延迟-然后-截图的模式，避免调用者重复代码

/// 延迟区域截图 - 打开 overlay 选择区域
pub fn delayed_region_capture(app: &AppHandle) {
  // No pre-overlay delay for region -- delay happens after selection
  if let Err(e) = overlay::open_overlay(app) {
    eprintln!("Region capture failed: {e}");
  }
}

/// 延迟窗口截图 - 打开 overlay 窗口模式
pub fn delayed_window_capture(app: &AppHandle) {
  // 窗口模式无预延迟 - 延迟在选择后发生
  if let Err(e) = overlay::open_overlay_with_mode(app, "window") {
    eprintln!("Window capture failed: {e}");
  }
}

/// 延迟全屏截图 - 根据配置决定是否显示倒计时
pub fn delayed_fullscreen_capture(app: &AppHandle) {
  let (mode, delay) = {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    (state.config.fullscreen_mode.clone(), state.config.capture_delay)
  };

  if mode == "select" {
    // Select screen uses overlay — delay handled in captureWithDelay on frontend
    if let Err(e) = overlay::open_overlay_with_mode(app, "select_screen") {
      eprintln!("Select screen overlay failed: {e}");
    }
    return;
  }

  if delay > 0 {
    // Prevent double-fire: if a delayed capture is already pending, ignore
    if app.state::<Mutex<AppState>>().lock_or_recover().delayed_capture.is_some() {
      return;
    }

    // Clean up any leftover countdown from a previous capture
    if let Some(w) = app.get_webview_window("countdown") { w.hide().ok(); w.destroy().ok(); }
    if let Some(w) = app.get_webview_window("delay-border") { w.hide().ok(); w.destroy().ok(); }

    // Detect which monitor the cursor is on NOW (before the countdown runs)
    // so "current screen" captures the right one even if the user moves the cursor.
    // Coordinates are physical screen pixels — prepare_delayed_capture expects physical.
    let (cursor_monitor_idx, countdown_x, countdown_y) = {
      let monitors = xcap::Monitor::all().unwrap_or_default();
      let (cx, cy) = capture::get_cursor_position_public();
      let idx = monitors.iter().position(|m| {
        let Ok(mx) = m.x() else { return false };
        let Ok(my) = m.y() else { return false };
        let Ok(mw) = m.width() else { return false };
        let Ok(mh) = m.height() else { return false };
        cx >= mx && cx < mx + mw as i32 && cy >= my && cy < my + mh as i32
      }).unwrap_or(0);
      let (px, py) = if let Some(m) = monitors.get(idx) {
        (m.x().unwrap_or(0) as f64 + 16.0, m.y().unwrap_or(0) as f64 + 16.0)
      } else {
        (16.0, 16.0)
      };
      (idx, px, py)
    };

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
      // For "current" mode, save the specific monitor index so it captures
      // the right screen even if the cursor moves during countdown.
      let params = if mode == "current" {
        serde_json::json!({ "mode": "select_screen", "monitorIndex": cursor_monitor_idx })
      } else {
        serde_json::json!({ "mode": "fullscreen" })
      };

      if let Err(e) = prepare_delayed_capture(app, params, countdown_x, countdown_y, None, None, None, None).await {
        eprintln!("Fullscreen delayed capture failed: {e}");
      }
    });
  } else {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
      if let Err(e) = do_fullscreen_capture(&app).await {
        eprintln!("Fullscreen capture failed: {e}");
      }
    });
  }
}

/// 延迟 OCR 截图 - 打开 overlay OCR 模式
pub fn delayed_ocr_capture(app: &AppHandle) {
  // OCR 模式无预延迟 - 延迟在选择后发生
  if let Err(e) = overlay::open_overlay_with_mode(app, "ocr") {
    eprintln!("OCR overlay failed: {e}");
  }
}

// -- 悬浮窗辅助命令：包装为非 Tauri command 的公开函数 --

/// OCR 截图（悬浮窗调用）
#[tauri::command]
pub fn trigger_ocr_capture(app: AppHandle) {
  delayed_ocr_capture(&app);
}

/// 区域录制入口（悬浮窗调用）— 打开 overlay 选择区域后自动开始录制
#[tauri::command]
pub fn start_region_recording_ui(app: AppHandle) {
  if let Err(e) = overlay::open_overlay_with_mode(&app, "record_region") {
    eprintln!("Record region overlay failed: {e}");
  }
}

/// 标注文件对话框（悬浮窗调用）
#[tauri::command]
pub async fn annotate_file_dialog(app: AppHandle) {
  use tauri_plugin_dialog::DialogExt;
  if let Some(path) = app.dialog().file()
    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
    .blocking_pick_file()
  {
    if let Err(e) = annotate_file_from_path(&app, &std::path::PathBuf::from(path.to_string())) {
      eprintln!("Annotate file failed: {e}");
    }
  }
}

/// 退出应用（悬浮窗调用）
#[tauri::command]
pub fn exit_app(app: AppHandle) {
  app.exit(0);
}

// -- 截图命令 --

/// 触发区域截图 - 打开 overlay 选择区域
#[tauri::command]
pub fn trigger_region_capture(app: AppHandle) -> Result<(), AppError> {
  overlay::open_overlay(&app)
}

/// 触发全屏截图 - 直接执行全屏截图
#[tauri::command]
pub async fn trigger_fullscreen_capture(app: AppHandle) -> Result<CaptureResultDto, AppError> {
  do_fullscreen_capture(&app).await
}

/// 触发窗口截图 - 打开 overlay 窗口模式
#[tauri::command]
pub fn trigger_window_capture(app: AppHandle) -> Result<(), AppError> {
  overlay::open_overlay_with_mode(&app, "window")
}

/// 执行全屏截图 - 包含防重复检查和状态管理
pub async fn do_fullscreen_capture(app: &AppHandle) -> Result<CaptureResultDto, AppError> {
  // 防止重复截图和并发批注
  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    if state.is_capturing || state.is_annotating || state.is_recording {
      return Ok(CaptureResultDto { filepath: None, copied_to_clipboard: false });
    }
    state.is_capturing = true;
  }

  let result = do_fullscreen_capture_inner(app).await;

  // Always reset is_capturing, even on error (annotation sets its own flag)
  app.state::<Mutex<AppState>>().lock_or_recover().is_capturing = false;

  result
}

/// 全屏截图内部实现 - 实际执行截图逻辑
async fn do_fullscreen_capture_inner(app: &AppHandle) -> Result<CaptureResultDto, AppError> {
  let t0 = std::time::Instant::now();
  let fullscreen_mode = app.state::<Mutex<AppState>>().lock_or_recover().config.fullscreen_mode.clone();
  let screen = match fullscreen_mode.as_str() {
    "current" => capture::capture_monitor_at_cursor()?,
    _ => capture::capture_all_monitors()?,
  };
  eprintln!("[timing] fullscreen BitBlt ({}x{}, mode={}): {:?}", screen.width, screen.height, fullscreen_mode, t0.elapsed());

  // Fallback: detect blank screenshot in case permission check passed but
  let annotate = app.state::<Mutex<AppState>>().lock_or_recover().config.annotate_captures;

  if annotate {
    return open_annotation_for_image(app, screen.image).await;
  }

  finalize_capture(app, &screen.image)
}

/// 完成区域截图 - 由前端 overlay 调用
#[tauri::command]
pub async fn complete_region_capture(
  app: AppHandle,
  x1: u32,
  y1: u32,
  x2: u32,
  y2: u32,
  force_annotate: Option<bool>,
  toggle_save: Option<bool>,
) -> Result<CaptureResultDto, AppError> {
  let force_annotate = force_annotate.unwrap_or(false);
  let toggle_save = toggle_save.unwrap_or(false);

  // Hide overlay immediately (don't destroy -- we're still inside its webview command)
  if let Some(overlay) = app.get_webview_window("overlay") {
    overlay.hide().ok();
  }

  let result = complete_region_capture_inner(&app, x1, y1, x2, y2, force_annotate, toggle_save).await;

  // Always close overlay to avoid leaking the window.
  // Safe to call even if inner function already closed it (idempotent).
  let app2 = app.clone();
  tauri::async_runtime::spawn(async move { overlay::close_overlay(&app2); });

  result
}

/// 区域截图内部实现 - 处理坐标转换和图像裁剪
async fn complete_region_capture_inner(
  app: &AppHandle,
  x1: u32,
  y1: u32,
  x2: u32,
  y2: u32,
  force_annotate: bool,
  toggle_save: bool,
) -> Result<CaptureResultDto, AppError> {
  let t0 = std::time::Instant::now();

  let left = x1.min(x2);
  let top = y1.min(y2);
  let right = x1.max(x2);
  let bottom = y1.max(y2);
  let w = right - left;
  let h = bottom - top;

  if w < 3 || h < 3 {
    return Err(AppError::Capture("Selection too small".to_string()));
  }

  // Use pre-captured image if available (freeze mode crops from the pre-capture).
  let has_pending = app.state::<Mutex<AppState>>().lock_or_recover().pending_screenshot.is_some();

  // Coordinates here are image-space (already converted from screen-space by the caller).
  let image = if has_pending {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    let screenshot = state
      .pending_screenshot
      .as_ref()
      .ok_or_else(|| AppError::Capture("No pending screenshot".to_string()))?;
    let img = safe_crop(screenshot, left, top, w, h)?;
    eprintln!("[timing] crop from pending: {:?}", t0.elapsed());
    img
  } else {
    // The native overlay daemon already waits one compositor frame (16ms on macOS,
    // DwmFlush on Windows) before sending its result, so the window is already gone.
    // No additional sleep needed.
    eprintln!("[timing] compositor wait: {:?}", t0.elapsed());
    // Capture just the selected region via BitBlt — much faster than
    // capturing the full desktop and cropping.
    let img = capture::capture_region(left as i32, top as i32, w, h)?;
    eprintln!("[timing] region capture: {:?}", t0.elapsed());
    img
  };

  eprintln!("[timing] image ready ({}x{}): {:?}", image.width(), image.height(), t0.elapsed());

  // Check if we should open annotation editor (config setting or shift-key override)
  let annotate = force_annotate
    || app.state::<Mutex<AppState>>().lock_or_recover().config.annotate_captures;

  if annotate {
    return open_annotation_for_image(app, image).await;
  }

  let result = finalize_capture_with_toggle(app, &image, toggle_save);
  eprintln!("[timing] *** TOTAL mouse-up → clipboard: {:?} ***", t0.elapsed());
  result
}

// -- 原生 overlay 调度（由 overlay daemon 结果处理程序调用）--

/// 当选择区域时由原生 overlay daemon 调用
/// 包装现有的 complete_region_capture_inner，添加 overlay 特定流程
pub async fn complete_region_capture_from_overlay(
  app: &AppHandle,
  x1: i32, y1: i32, x2: i32, y2: i32,
  shift: bool, alt: bool,
) -> Result<CaptureResultDto, AppError> {
  let has_pending = app.state::<Mutex<AppState>>().lock_or_recover().pending_screenshot.is_some();

  if has_pending {
    // Freeze mode: crop from pre-captured image using image-space coords.
    // Daemon sends logical screen points; the pre-captured image is at physical
    // pixel resolution. Use dynamic image:bounds ratio for correct scaling.
    let (bx, by, sx, sy) = {
      let s = app.state::<Mutex<AppState>>();
      let state = s.lock_or_recover();
      let (bx, by, bw, bh) = state.cached_bounds.unwrap_or_else(|| {
        let b = capture::get_desktop_bounds().unwrap_or(
          capture::DesktopBounds { x: 0, y: 0, width: 1, height: 1 }
        );
        (b.x, b.y, b.width, b.height)
      });
      let (img_w, img_h) = state.pending_screenshot.as_ref()
        .map(|s| (s.width(), s.height()))
        .unwrap_or((bw, bh));
      (bx, by,
       img_w as f64 / bw.max(1) as f64,
       img_h as f64 / bh.max(1) as f64)
    };

    let img_x1 = (((x1.min(x2) - bx) as f64 * sx).max(0.0)) as u32;
    let img_y1 = (((y1.min(y2) - by) as f64 * sy).max(0.0)) as u32;
    let img_x2 = (((x1.max(x2) - bx) as f64 * sx).max(0.0)) as u32;
    let img_y2 = (((y1.max(y2) - by) as f64 * sy).max(0.0)) as u32;
    complete_region_capture_inner(app, img_x1, img_y1, img_x2, img_y2, shift, alt).await
  } else {
    // Live mode: use screen coords directly — capture_region uses BitBlt
    // which operates in screen space. Pass raw screen coords as-is.
    let sx = x1.min(x2);
    let sy = y1.min(y2);
    let sw = (x1.max(x2) - sx) as u32;
    let sh = (y1.max(y2) - sy) as u32;
    complete_region_capture_live(app, sx, sy, sw, sh, shift, alt).await
  }
}

/// Live 模式区域截图 - 使用 BitBlt 仅捕获选定区域
/// 屏幕坐标是绝对坐标（来自 daemon），无需全桌面捕获
async fn complete_region_capture_live(
  app: &AppHandle,
  screen_x: i32, screen_y: i32, w: u32, h: u32,
  force_annotate: bool, toggle_save: bool,
) -> Result<CaptureResultDto, AppError> {
  let t0 = std::time::Instant::now();

  if w < 3 || h < 3 {
    return Err(AppError::Capture("Selection too small".to_string()));
  }

  // No compositor wait needed — the daemon called DwmFlush() before sending
  // the result, guaranteeing the overlay window is fully removed.

  // On macOS, the daemon now sends logical screen points (already divided
  // by its scale_factor). ScreenCaptureKit expects logical points, so no
  // conversion needed here.

  // Capture just the selected region (ScreenCaptureKit on macOS, BitBlt on Windows)
  let image = capture::capture_region(screen_x, screen_y, w, h)?;
  eprintln!("[timing] region capture ({}x{}): {:?}", w, h, t0.elapsed());

  let annotate = force_annotate
    || app.state::<Mutex<AppState>>().lock_or_recover().config.annotate_captures;

  if annotate {
    return open_annotation_for_image(app, image).await;
  }

  let result = finalize_capture_with_toggle(app, &image, toggle_save);
  eprintln!("[timing] finalize done: {:?}", t0.elapsed());
  result
}

/// 当选择窗口时由原生 overlay daemon 调用
pub async fn complete_window_capture_from_overlay(
  app: &AppHandle,
  left: i32, top: i32, right: i32, bottom: i32,
  shift: bool, alt: bool,
) -> Result<CaptureResultDto, AppError> {
  let has_pending = app.state::<Mutex<AppState>>().lock_or_recover().pending_screenshot.is_some();

  if !has_pending {
    // Live mode: BitBlt the window bounds directly
    let w = (right - left).max(0) as u32;
    let h = (bottom - top).max(0) as u32;
    return complete_region_capture_live(app, left, top, w, h, shift, alt).await;
  }

  complete_window_capture_inner(app, left, top, right, bottom, shift, alt).await
}

// -- OCR 截图命令 --

/// 完成 OCR 区域截图 - 识别选定区域的文字
#[tauri::command]
pub async fn complete_ocr_capture(
  app: AppHandle,
  x1: u32,
  y1: u32,
  x2: u32,
  y2: u32,
) -> Result<String, AppError> {
  // Hide overlay immediately
  if let Some(overlay) = app.get_webview_window("overlay") {
    overlay.hide().ok();
  }

  let result = complete_ocr_capture_inner(&app, x1, y1, x2, y2).await;

  let app2 = app.clone();
  tauri::async_runtime::spawn(async move { overlay::close_overlay(&app2); });

  result
}

/// 由原生 overlay daemon 调用，完成 OCR 区域识别
pub async fn complete_ocr_capture_from_overlay(
  app: &AppHandle,
  x1: u32, y1: u32, x2: u32, y2: u32,
) -> Result<String, AppError> {
  complete_ocr_capture_inner(app, x1, y1, x2, y2).await
}

/// OCR 截图内部实现 - 执行图像裁剪和文字识别
async fn complete_ocr_capture_inner(
  app: &AppHandle,
  x1: u32,
  y1: u32,
  x2: u32,
  y2: u32,
) -> Result<String, AppError> {
  let left = x1.min(x2);
  let top = y1.min(y2);
  let right = x1.max(x2);
  let bottom = y1.max(y2);
  let w = right - left;
  let h = bottom - top;

  if w < 3 || h < 3 {
    return Err(AppError::Ocr("Selection too small".to_string()));
  }

  // Get the cropped image (same logic as region capture)
  let has_pending = app.state::<Mutex<AppState>>().lock_or_recover().pending_screenshot.is_some();

  let image = if has_pending {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    let screenshot = state
      .pending_screenshot
      .as_ref()
      .ok_or_else(|| AppError::Ocr("No pending screenshot".to_string()))?;
    safe_crop(screenshot, left, top, w, h)?
  } else {
    let _ = tauri::async_runtime::spawn_blocking(|| {
      std::thread::sleep(std::time::Duration::from_millis(50));
    }).await;
    let screen = capture::capture_all_monitors()?;
    safe_crop(&screen.image, left, top, w, h)?
  };

  // Run OCR on a blocking thread (WinRT async / Vision sync both block)
  let text = tauri::async_runtime::spawn_blocking(move || {
    crate::ocr::recognize_text(&image)
  }).await.map_err(|e| AppError::Ocr(format!("OCR task panicked: {e}")))?
    ?;

  if text.is_empty() {
    use tauri_plugin_notification::NotificationExt;
    app.notification()
      .builder()
      .title("OCR")
      .body("未识别到文字")
      .show()
      .ok();
    return Ok(String::new());
  }

  // Copy recognized text to clipboard
  capture::copy_text_to_clipboard(&text)?;

  // Notify with a preview of the recognized text
  use tauri_plugin_notification::NotificationExt;
  let preview: String = text.chars().take(80).collect();
  let body = if text.len() > 80 {
    format!("{}...", preview)
  } else {
    preview
  };
  app.notification()
    .builder()
    .title("文字已复制到剪贴板")
    .body(&body)
    .show()
    .ok();

  Ok(text)
}

// -- 图像 OCR 识别（用于批注编辑器的抓取文字工具）--

/// 对 base64 编码的图像执行 OCR 识别
#[tauri::command]
pub async fn ocr_image(
  app: AppHandle,
  image_base64: String,
) -> Result<String, AppError> {
  let png_bytes = base64::Engine::decode(
    &base64::engine::general_purpose::STANDARD,
    &image_base64,
  )
  .map_err(|e| AppError::Ocr(format!("Failed to decode base64: {e}")))?;

  let img = image::load_from_memory(&png_bytes)
    .map_err(|e| AppError::Ocr(format!("Failed to decode image: {e}")))?
    .to_rgba8();

  let text = tauri::async_runtime::spawn_blocking(move || {
    crate::ocr::recognize_text(&img)
  }).await.map_err(|e| AppError::Ocr(format!("OCR task panicked: {e}")))?
    ?;

  if text.is_empty() {
    use tauri_plugin_notification::NotificationExt;
    app.notification()
      .builder()
      .title("OCR")
      .body("未识别到文字")
      .show()
      .ok();
    return Ok(String::new());
  }

  capture::copy_text_to_clipboard(&text)?;

  use tauri_plugin_notification::NotificationExt;
  let preview: String = text.chars().take(80).collect();
  let body = if text.len() > 80 {
    format!("{}...", preview)
  } else {
    preview
  };
  app.notification()
    .builder()
    .title("文字已复制到剪贴板")
    .body(&body)
    .show()
    .ok();

  Ok(text)
}

// -- 窗口捕获命令 --

/// 获取光标位置的窗口信息
#[tauri::command]
pub fn get_window_at_cursor(app: AppHandle) -> Option<window_capture::WindowRect> {
  let exclude_id = app.state::<Mutex<AppState>>().lock_or_recover().overlay_window_id;
  let (cx, cy) = window_capture::get_cursor_pos()?;
  window_capture::get_window_rect_at(cx, cy, exclude_id)
}

/// 完成窗口截图 - 由前端 overlay 调用
#[tauri::command]
pub async fn complete_window_capture(
  app: AppHandle,
  left: i32,
  top: i32,
  right: i32,
  bottom: i32,
  force_annotate: Option<bool>,
  toggle_save: Option<bool>,
) -> Result<CaptureResultDto, AppError> {
  let force_annotate = force_annotate.unwrap_or(false);
  let toggle_save = toggle_save.unwrap_or(false);

  // Hide overlay immediately
  if let Some(overlay) = app.get_webview_window("overlay") {
    overlay.hide().ok();
  }

  let result = complete_window_capture_inner(&app, left, top, right, bottom, force_annotate, toggle_save).await;

  // Always close overlay to avoid leaking the window.
  // Safe to call even if already closed (idempotent).
  let app2 = app.clone();
  tauri::async_runtime::spawn(async move { overlay::close_overlay(&app2); });

  result
}

/// 窗口截图内部实现 - 处理坐标转换和图像裁剪
async fn complete_window_capture_inner(
  app: &AppHandle,
  left: i32,
  top: i32,
  right: i32,
  bottom: i32,
  force_annotate: bool,
  toggle_save: bool,
) -> Result<CaptureResultDto, AppError> {
  if right <= left || bottom <= top {
    return Err(AppError::Capture("Invalid window bounds".to_string()));
  }

  let w = (right - left) as u32;
  let h = (bottom - top) as u32;

  if w < 3 || h < 3 {
    return Err(AppError::Capture("Window too small".to_string()));
  }

  // Use pre-captured image if available (on macOS, all modes pre-capture to
  // avoid timing issues with overlay compositing after hide).
  let has_pending = app.state::<Mutex<AppState>>().lock_or_recover().pending_screenshot.is_some();

  // xcap window coordinates are in logical points on macOS but physical pixels
  // on Windows. The captured image is always in physical pixels. Compute the
  // scale factor so we crop at the correct physical pixel offsets.
  // Use cached bounds from overlay open when available.
  let bounds = {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    match state.cached_bounds {
      Some((x, y, w, h)) => capture::DesktopBounds { x, y, width: w, height: h },
      None => {
        drop(state);
        capture::get_desktop_bounds()?
      }
    }
  };

  let image = if has_pending {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    let screenshot = state
      .pending_screenshot
      .as_ref()
      .ok_or_else(|| AppError::Capture("No pending screenshot".to_string()))?;
    let sx = screenshot.width() as f64 / bounds.width.max(1) as f64;
    let sy = screenshot.height() as f64 / bounds.height.max(1) as f64;
    let crop_x = ((left - bounds.x) as f64 * sx).max(0.0) as u32;
    let crop_y = ((top - bounds.y) as f64 * sy).max(0.0) as u32;
    let w = ((right - left) as f64 * sx).max(1.0) as u32;
    let h = ((bottom - top) as f64 * sy).max(1.0) as u32;
    safe_crop(screenshot, crop_x, crop_y, w, h)?
  } else {
    // Capture fresh after overlay is hidden (outer function already hid it)
    let _ = tauri::async_runtime::spawn_blocking(|| {
      std::thread::sleep(std::time::Duration::from_millis(50));
    }).await;
    let screen = capture::capture_all_monitors()?;
    let sx = screen.image.width() as f64 / bounds.width.max(1) as f64;
    let sy = screen.image.height() as f64 / bounds.height.max(1) as f64;
    let crop_x = ((left - screen.origin_x) as f64 * sx).max(0.0) as u32;
    let crop_y = ((top - screen.origin_y) as f64 * sy).max(0.0) as u32;
    let w = ((right - left) as f64 * sx).max(1.0) as u32;
    let h = ((bottom - top) as f64 * sy).max(1.0) as u32;
    safe_crop(&screen.image, crop_x, crop_y, w, h)?
  };

  // Check if we should open annotation editor (config setting or shift-key override)
  let annotate = force_annotate
    || app.state::<Mutex<AppState>>().lock_or_recover().config.annotate_captures;

  if annotate {
    return open_annotation_for_image(app, image).await;
  }

  finalize_capture_with_toggle(app, &image, toggle_save)
}

// -- 显示器选择命令 --

/// 获取显示器列表信息
#[tauri::command]
pub fn get_monitor_list() -> Result<Vec<capture::MonitorInfo>, AppError> {
  capture::get_monitor_info()
}

/// 完成选择显示器截图 - 捕获指定显示器
#[tauri::command]
pub async fn complete_select_screen_capture(
  app: AppHandle,
  monitor_index: usize,
) -> Result<CaptureResultDto, AppError> {
  // Hide overlay first (webview path — daemon path already closed it)
  if let Some(overlay) = app.get_webview_window("overlay") {
    overlay.hide().ok();
  }

  // No compositor sleep needed — daemon calls DwmFlush before sending result.
  // capture_monitor uses BitBlt on Windows (fast).
  let t0 = std::time::Instant::now();
  let screen = capture::capture_monitor(monitor_index)?;
  eprintln!("[timing] monitor BitBlt ({}x{}): {:?}", screen.width, screen.height, t0.elapsed());

  // Close overlay
  overlay::close_overlay(&app);

  let annotate = app.state::<Mutex<AppState>>().lock_or_recover().config.annotate_captures;
  if annotate {
    return open_annotation_for_image(&app, screen.image).await;
  }

  finalize_capture(&app, &screen.image)
}

// -- 批注命令 --

/// 存储图像并打开批注编辑器窗口
/// 设置 is_annotating 以阻止并发截图
/// 将图像写入临时文件，通过 asset 协议加载（无 base64 IPC 开销）
async fn open_annotation_for_image(
  app: &AppHandle,
  image: image::RgbaImage,
) -> Result<CaptureResultDto, AppError> {
  let t0 = std::time::Instant::now();
  // Write raw RGBA bytes to temp file — no encoding, just a memcpy.
  // JS loads the raw bytes and creates an ImageData directly.
  let temp_path = std::env::temp_dir().join("qs_annotation.raw");
  std::fs::write(&temp_path, image.as_raw())
    .map_err(|e| AppError::Annotation(format!("Failed to write temp file: {e}")))?;
  eprintln!("[timing] annotation raw RGBA write ({}x{}, {} bytes): {:?}",
    image.width(), image.height(), image.as_raw().len(), t0.elapsed());

  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    state.pending_annotation = Some(image);
    state.pending_annotation_path = Some(temp_path);
    state.is_annotating = true;
  }

  if let Err(e) = overlay::open_annotation_window(app) {
    // Reset annotation state so future captures aren't permanently blocked
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    state.is_annotating = false;
    state.pending_annotation = None;
    state.pending_annotation_path = None;
    return Err(e);
  }

  // Return a placeholder -- the actual save happens from the annotation editor
  Ok(CaptureResultDto {
    filepath: None,
    copied_to_clipboard: false,
  })
}

/// 批注编辑器：获取临时文件路径 - 前端通过 Tauri 的 asset 协议加载
#[tauri::command]
pub fn get_pending_annotation(app: AppHandle) -> Result<(String, u32, u32), AppError> {
  let s = app.state::<Mutex<AppState>>();
  let state = s.lock_or_recover();
  let path = state.pending_annotation_path
    .as_ref()
    .map(|p| p.to_string_lossy().to_string())
    .ok_or_else(|| AppError::Annotation("No pending annotation image".to_string()))?;
  let (w, h) = state.pending_annotation
    .as_ref()
    .map(|img| (img.width(), img.height()))
    .unwrap_or((0, 0));
  Ok((path, w, h))
}

/// 通过 IPC 返回原始 RGBA 像素数据 - Tauri 将 Vec<u8> 作为二进制 ArrayBuffer 发送
#[tauri::command]
pub fn get_pending_annotation_data(app: AppHandle) -> Result<(Vec<u8>, u32, u32), AppError> {
  let t0 = std::time::Instant::now();
  let s = app.state::<Mutex<AppState>>();
  let state = s.lock_or_recover();
  let path = state.pending_annotation_path
    .as_ref()
    .ok_or_else(|| AppError::Annotation("No pending annotation image".to_string()))?;
  let (w, h) = state.pending_annotation
    .as_ref()
    .map(|img| (img.width(), img.height()))
    .unwrap_or((0, 0));
  let data = std::fs::read(path)
    .map_err(|e| AppError::Annotation(format!("Failed to read annotation file: {e}")))?;
  eprintln!("[timing] annotation IPC binary transfer ({} bytes, {}x{}): {:?}", data.len(), w, h, t0.elapsed());
  Ok((data, w, h))
}

/// 批注编辑器：获取修饰键到工具的配置映射
#[tauri::command]
pub fn get_annotation_config(app: AppHandle) -> AnnotationConfigDto {
  let s = app.state::<Mutex<AppState>>();
  let state = s.lock_or_recover();
  AnnotationConfigDto {
    shift_tool: state.config.annotate_shift_tool.clone(),
    ctrl_tool: state.config.annotate_ctrl_tool.clone(),
    alt_tool: state.config.annotate_alt_tool.clone(),
    default_tool: state.config.annotate_default_tool.clone(),
    right_default_tool: state.config.annotate_right_default_tool.clone(),
    right_shift_tool: state.config.annotate_right_shift_tool.clone(),
    right_ctrl_tool: state.config.annotate_right_ctrl_tool.clone(),
    right_alt_tool: state.config.annotate_right_alt_tool.clone(),
  }
}

/// 批注编辑器：保存合成后的批注图像
/// 接收 base64 编码的 PNG 图像
/// 如果 annotation_source_path 已设置（文件批注），保存在原文件旁边
#[tauri::command]
pub async fn save_annotated_capture(
  app: AppHandle,
  image_base64: String,
) -> Result<CaptureResultDto, AppError> {
  eprintln!("[annotation] save_annotated_capture called, base64 len={}", image_base64.len());
  // Limit decoded size to prevent OOM from crafted input (~100MB decoded)
  const MAX_BASE64_LEN: usize = 134_000_000;
  if image_base64.len() > MAX_BASE64_LEN {
    return Err(AppError::Annotation("Image data too large".to_string()));
  }

  // Decode base64 PNG to RgbaImage
  let png_bytes = base64::Engine::decode(
    &base64::engine::general_purpose::STANDARD,
    &image_base64,
  )
  .map_err(|e| AppError::Annotation(format!("Failed to decode base64: {e}")))?;

  let img = image::load_from_memory_with_format(&png_bytes, image::ImageFormat::Png)
    .map_err(|e| AppError::Annotation(format!("Failed to decode PNG: {e}")))?
    .to_rgba8();

  // Check if this is a file annotation (save beside original) or a capture annotation
  let source_path = app.state::<Mutex<AppState>>().lock_or_recover()
    .annotation_source_path.clone();

  let result = if let Some(ref src) = source_path {
    save_annotated_beside(src, &img, &app)?
  } else {
    finalize_capture(&app, &img)?
  };

  // Close annotation window and clean up state (including is_annotating)
  let app2 = app.clone();
  tauri::async_runtime::spawn(async move { overlay::close_annotation_window(&app2); });

  Ok(result)
}

/// 在原文件旁边保存批注图像，文件名为 "name-annotated.ext"
fn save_annotated_beside(
  source: &PathBuf,
  img: &RgbaImage,
  app: &AppHandle,
) -> Result<CaptureResultDto, AppError> {
  let stem = source.file_stem()
    .map(|s| s.to_string_lossy().to_string())
    .unwrap_or_else(|| "annotated".to_string());
  let ext = source.extension()
    .map(|e| e.to_string_lossy().to_string())
    .unwrap_or_else(|| "png".to_string());
  let parent = source.parent()
    .ok_or_else(|| AppError::Annotation("Cannot determine parent directory".to_string()))?;

  let out_name = format!("{stem}-annotated.{ext}");
  let out_path = parent.join(&out_name);

  // Encode based on extension
  let dyn_img = image::DynamicImage::ImageRgba8(img.clone());
  dyn_img.save(&out_path)
    .map_err(|e| AppError::Annotation(format!("Failed to save annotated image: {e}")))?;

  let filepath_str = out_path.to_string_lossy().to_string();

  // Update history and tray
  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    state.add_to_history(out_path.clone());
    state.last_saved_path = Some(out_path);
  }
  tray::refresh_tray_menu(app);

  // Also copy to clipboard if configured
  let config = app.state::<Mutex<AppState>>().lock_or_recover().config.clone();
  let copied = if config.clipboard_action == "image" {
    capture::copy_to_clipboard(img).unwrap_or(());
    true
  } else {
    false
  };

  Ok(CaptureResultDto { filepath: Some(filepath_str), copied_to_clipboard: copied })
}

/// 独立批注功能 - 全屏截图后打开批注画布
/// 不保存文件到磁盘，仅在批注编辑器中展示截图供标注
#[tauri::command]
pub async fn start_annotation(app: AppHandle) -> Result<(), AppError> {
  // 防止重复截图和并发批注/录制
  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    if state.is_capturing || state.is_annotating || state.is_recording {
      return Ok(());
    }
    state.is_capturing = true;
  }

  // 全屏截图
  let screen = capture::capture_all_monitors()?;

  // 重置截图标志（批注窗口有自己的状态管理）
  app.state::<Mutex<AppState>>().lock_or_recover().is_capturing = false;

  // 打开批注窗口
  open_annotation_for_image(&app, screen.image).await?;

  Ok(())
}

/// 为磁盘上的现有图像文件打开批注编辑器
pub fn annotate_file_from_path(app: &AppHandle, path: &std::path::Path) -> Result<(), AppError> {
  // Block if already capturing/annotating
  {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    if state.is_capturing || state.is_annotating || state.is_recording {
      return Ok(());
    }
  }

  let img = image::open(path)
    .map_err(|e| AppError::Annotation(format!("Failed to open image: {e}")))?
    .to_rgba8();

  // Write raw RGBA bytes — no encoding overhead
  let temp_path = std::env::temp_dir().join("qs_annotation.raw");
  std::fs::write(&temp_path, img.as_raw())
    .map_err(|e| AppError::Annotation(format!("Failed to write temp file: {e}")))?;

  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    state.pending_annotation = Some(img);
    state.pending_annotation_path = Some(temp_path);
    state.annotation_source_path = Some(path.to_path_buf());
    state.is_annotating = true;
  }

  if let Err(e) = overlay::open_annotation_window(app) {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    state.is_annotating = false;
    state.pending_annotation = None;
    state.pending_annotation_path = None;
    state.annotation_source_path = None;
    return Err(e);
  }

  Ok(())
}

/// Tauri 命令包装 - 用于托盘文件选择器的 annotate_file_from_path
#[tauri::command]
pub async fn annotate_file(app: AppHandle, path: String) -> Result<(), AppError> {
  annotate_file_from_path(&app, std::path::Path::new(&path))
}

/// 批注编辑器：取消不保存
#[tauri::command]
pub async fn cancel_annotation(app: AppHandle) {
  if let Some(win) = app.get_webview_window("annotation") {
    win.hide().ok();
  }
  let app2 = app.clone();
  tauri::async_runtime::spawn(async move { overlay::close_annotation_window(&app2); });
}

/// 取消截图操作 - 关闭 overlay
#[tauri::command]
pub async fn cancel_capture(app: AppHandle) -> Result<(), AppError> {
  if let Some(overlay) = app.get_webview_window("overlay") {
    overlay.hide().ok();
  }
  let app2 = app.clone();
  tauri::async_runtime::spawn(async move { overlay::close_overlay(&app2); });
  Ok(())
}

// -- 配置命令 --

/// 获取当前配置
#[tauri::command]
pub fn get_config(app: AppHandle) -> crate::config::AppConfig {
  app.state::<Mutex<AppState>>().lock_or_recover().config.clone()
}

/// 保存配置 - 包含验证逻辑
#[tauri::command]
pub async fn save_config(
  app: AppHandle,
  new_config: crate::config::AppConfig,
) -> Result<(), AppError> {
  // Validate format
  match new_config.format.as_str() {
    "png" | "jpg" | "jpeg" | "webp" => {}
    other => return Err(AppError::Config(format!("Invalid image format: {other}"))),
  }

  // Validate capture delay
  match new_config.capture_delay {
    0 | 3 | 5 | 10 => {}
    other => return Err(AppError::Config(format!("Invalid capture delay: {other}"))),
  }

  // Validate capture_mode
  match new_config.capture_mode.as_str() {
    "live" | "freeze" | "instant" => {}
    other => return Err(AppError::Config(format!("Invalid capture mode: {other}"))),
  }

  // Validate recording format
  match new_config.recording_format.as_str() {
    "mp4" | "gif" => {}
    other => return Err(AppError::Config(format!("Invalid recording format: {other}"))),
  }

  // Validate recording FPS
  match new_config.recording_fps {
    10 | 15 | 24 | 30 => {}
    other => return Err(AppError::Config(format!("Invalid recording FPS: {other}"))),
  }

  // Validate GIF settings
  if new_config.gif_max_width < 100 || new_config.gif_max_width > 3840 {
    return Err(AppError::Config(format!(
      "GIF max width must be 100-3840, got {}", new_config.gif_max_width
    )));
  }
  if new_config.gif_max_duration > 120 {
    return Err(AppError::Config(format!(
      "GIF max duration must be 0-120s, got {}", new_config.gif_max_duration
    )));
  }

  // Validate filename_suffix as a chrono format string
  let has_bad_format = chrono::format::strftime::StrftimeItems::new(&new_config.filename_suffix)
    .any(|item| matches!(item, chrono::format::Item::Error));
  if has_bad_format {
    return Err(AppError::Config("Invalid date format in filename suffix".to_string()));
  }

  // Compare with current config to avoid unnecessary side effects during
  // real-time auto-save (hotkey re-registration, startup toggle, etc.).
  let old_config = app.state::<Mutex<AppState>>().lock_or_recover().config.clone();

  let hotkeys_changed = old_config.hotkey_region != new_config.hotkey_region
    || old_config.hotkey_fullscreen != new_config.hotkey_fullscreen
    || old_config.hotkey_window != new_config.hotkey_window
    || old_config.hotkey_ocr != new_config.hotkey_ocr
    || old_config.hotkey_record != new_config.hotkey_record;

  // Only reload hotkeys when they actually changed -- avoids briefly
  // unregistering all global hotkeys on every unrelated settings tweak.
  if hotkeys_changed {
    hotkeys::reload_hotkeys_with_config(&app, &new_config)
      .map_err(|e| AppError::Config(e.to_string()))?;
  }

  // All validation passed -- now create directory (side-effect only on success path)
  if old_config.save_folder != new_config.save_folder {
    let folder = std::path::PathBuf::from(&new_config.save_folder);
    std::fs::create_dir_all(&folder)?;
  }

  app.state::<Mutex<AppState>>().lock_or_recover().config = new_config.clone();
  config::save_config(&app, &new_config)?;

  if old_config.launch_on_startup != new_config.launch_on_startup {
    crate::startup::set_launch_on_startup(&app, new_config.launch_on_startup);
  }
  if old_config.explorer_context_menu != new_config.explorer_context_menu {
    crate::context_menu::set_context_menu(new_config.explorer_context_menu);
  }
  tray::refresh_tray_menu(&app);

  Ok(())
}

/// 获取默认配置
#[tauri::command]
pub fn get_default_config() -> crate::config::AppConfig {
  crate::config::AppConfig::default()
}

/// 打开文件夹选择对话框
#[tauri::command]
pub async fn pick_folder(app: AppHandle) -> Result<Option<String>, AppError> {
  use tauri_plugin_dialog::DialogExt;
  let folder = app.dialog().file().blocking_pick_folder();
  Ok(folder.map(|p| p.to_string()))
}

/// 验证保存文件夹是否有效
#[tauri::command]
pub fn validate_save_folder(folder: String) -> String {
  let path = std::path::PathBuf::from(&folder);
  if path.exists() {
    if path.is_dir() {
      // Try to check writability by creating a temp file
      let test_path = path.join(".quickshotter_write_test");
      match std::fs::write(&test_path, b"") {
        Ok(_) => {
          std::fs::remove_file(&test_path).ok();
          "ok".to_string()
        }
        Err(_) => "Folder exists but is not writable".to_string(),
      }
    } else {
      "Path exists but is not a directory".to_string()
    }
  } else {
    // Check if parent is writable
    if let Some(parent) = path.parent() {
      if parent.exists() && parent.is_dir() {
        "ok".to_string() // Parent exists, folder can be created
      } else {
        "Parent directory does not exist".to_string()
      }
    } else {
      "Invalid path".to_string()
    }
  }
}

// -- 工具函数 --

/// 带边界检查的裁剪 - 防止越界坐标导致 panic
fn safe_crop(img: &RgbaImage, x: u32, y: u32, w: u32, h: u32) -> Result<RgbaImage, AppError> {
  let iw = img.width();
  let ih = img.height();
  let x = x.min(iw.saturating_sub(1));
  let y = y.min(ih.saturating_sub(1));
  let w = w.min(iw.saturating_sub(x));
  let h = h.min(ih.saturating_sub(y));
  if w == 0 || h == 0 {
    return Err(AppError::Capture("Crop region outside image bounds".to_string()));
  }
  Ok(image::imageops::crop_imm(img, x, y, w, h).to_image())
}

/// 启动时预创建设置窗口（隐藏状态），以便打开时立即显示
pub fn precreate_settings_window(app: &AppHandle) {
  WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
    .title("胡氏屏保 设置")
    .inner_size(480.0, 620.0)
    .resizable(false)
    .center()
    .always_on_top(true)
    .visible(false)
    .build()
    .ok();
}

/// 显示设置窗口
#[tauri::command]
pub fn show_settings(app: AppHandle) {
  show_settings_window(&app);
}

/// 显示设置窗口的内部实现
pub fn show_settings_window(app: &AppHandle) {
  if let Some(window) = app.get_webview_window("settings") {
    window.show().ok();
    window.set_focus().ok();
  } else {
    // Fallback: create if it doesn't exist (shouldn't happen)
    precreate_settings_window(app);
    if let Some(window) = app.get_webview_window("settings") {
      window.show().ok();
      window.set_focus().ok();
    }
  }
}

// -- 录制辅助函数 --

/// 打开录制指示器窗口（显示录制时间和停止按钮）
fn open_recording_indicator(app: &AppHandle, pos: Option<(f64, f64)>) {
  if app.get_webview_window("recording-indicator").is_some() {
    return;
  }
  let mut builder = WebviewWindowBuilder::new(app, "recording-indicator", WebviewUrl::App("recording-indicator.html".into()))
    .title("Recording")
    .transparent(true)
    .decorations(false)
    .shadow(false)
    .always_on_top(true)
    .resizable(false)
    .inner_size(340.0, 36.0)
    .skip_taskbar(true);
  if let Some((x, y)) = pos {
    // Position above the recording region's top-left corner
    builder = builder.position(x, (y - 42.0).max(0.0));
  }
  if let Ok(win) = builder.build() {
    win.set_focus().ok();
  }
}

/// 关闭录制指示器窗口
fn close_recording_indicator(app: &AppHandle) {
  if let Some(win) = app.get_webview_window("recording-indicator") {
    win.destroy().ok();
  }
}

/// 显示悬浮窗 — 可移动的迷你操作面板，功能与托盘菜单一致
#[tauri::command]
pub fn show_floating_panel(app: AppHandle) {
  use tauri::{WebviewUrl, WebviewWindowBuilder};

  // 已存在则聚焦
  if let Some(win) = app.get_webview_window("floating-panel") {
    win.show().ok();
    win.set_focus().ok();
    return;
  }

  let builder = WebviewWindowBuilder::new(&app, "floating-panel", WebviewUrl::App("floating-panel.html".into()))
    .title("胡氏屏保")
    .decorations(false)
    .always_on_top(true)
    .resizable(false)
    .inner_size(220.0, 380.0)
    .skip_taskbar(true)
    .visible(false);

  if let Ok(win) = builder.build() {
    // 定位到鼠标光标位置
    #[cfg(target_os = "windows")]
    {
      use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
      let mut pt = windows::Win32::Foundation::POINT { x: 0, y: 0 };
      unsafe { let _ = GetCursorPos(&mut pt); }
      let _ = win.set_position(tauri::PhysicalPosition::new(pt.x as i32, pt.y as i32));
    }
    win.show().ok();
    win.set_focus().ok();
  }
}

/// 关闭悬浮窗
#[tauri::command]
pub fn hide_floating_panel(app: AppHandle) {
  if let Some(win) = app.get_webview_window("floating-panel") {
    win.destroy().ok();
  }
}

/// 构建录制管道配置 - 根据配置创建 PipelineConfig
fn build_pipeline_config(
  config: &crate::config::AppConfig,
  region: Option<crate::recording::RecordingRegion>,
  capture_source: crate::recording::CaptureSource,
) -> Result<crate::recording::PipelineConfig, AppError> {
  let format = match config.recording_format.as_str() {
    "gif" => crate::recording::RecordingFormat::Gif,
    _ => crate::recording::RecordingFormat::Mp4,
  };

  let ext = match format {
    crate::recording::RecordingFormat::Gif => "gif",
    crate::recording::RecordingFormat::Mp4 => "mp4",
  };

  let folder = std::path::PathBuf::from(&config.save_folder);
  std::fs::create_dir_all(&folder)?;

  let timestamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
  let prefix = capture::sanitize_filename_part(&config.recording_prefix);
  let filename = format!("{}_{}.{}", prefix, timestamp, ext);
  let output_path = folder.join(filename);

  Ok(crate::recording::PipelineConfig {
    format,
    fps: config.recording_fps,
    region,
    output_path,
    gif_max_duration_secs: config.gif_max_duration,
    gif_max_width: config.gif_max_width,
    capture_source,
  })
}

/// 发送录制完成通知
fn notify_recording(app: &AppHandle, path: &std::path::Path) {
  use tauri_plugin_notification::NotificationExt;
  let filename = path
    .file_name()
    .map(|n| n.to_string_lossy().to_string())
    .unwrap_or_else(|| "recording".to_string());
  app.notification()
    .builder()
    .title("Recording saved")
    .body(&filename)
    .extra("filepath", path.to_string_lossy().to_string())
    .show()
    .ok();
}

/// 在系统文件管理器中显示文件
#[tauri::command]
pub fn reveal_file(path: String) {
  let p = std::path::PathBuf::from(&path);
  if p.exists() {
    tray::open_in_explorer(&p);
  }
}

// -- 录制命令 --

/// 录制结果数据传输对象
#[derive(serde::Serialize)]
pub struct RecordingResultDto {
  pub filepath: Option<String>,       // 录制文件路径
  pub duration_secs: f64,             // 录制时长（秒）
  pub format: String,                 // 录制格式（mp4/gif）
}

/// 录制状态数据传输对象
#[derive(serde::Serialize)]
pub struct RecordingStateDto {
  pub is_recording: bool,             // 是否正在录制
  pub elapsed_secs: f64,              // 已录制时长（秒）
  pub format: String,                 // 录制格式
  pub saved_filepath: Option<String>, // 已保存的文件路径
}

/// 切换全屏录制 - 如果未录制则开始，已录制则停止保存
#[tauri::command]
pub async fn toggle_recording(app: AppHandle) -> Result<RecordingResultDto, AppError> {
  let is_recording = app.state::<Mutex<AppState>>().lock_or_recover().is_recording;
  eprintln!("[recording] toggle_recording called, is_recording={is_recording}");

  if is_recording {
    return stop_recording(app).await;
  }

  // 防止在截图或批注时录制
  let config = {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    if state.is_capturing || state.is_annotating {
      return Ok(RecordingResultDto { filepath: None, duration_secs: 0.0, format: String::new() });
    }
    state.config.clone()
  };

  // Windows: 使用 xcap 单显示器捕获
  let capture_source = crate::recording::CaptureSource::SingleMonitor(0);

  let pipeline_config = build_pipeline_config(&config, None, capture_source)?;
  let handle = crate::recording::pipeline::start_pipeline(pipeline_config)?;

  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    state.is_recording = true;
    state.recording_region = None;
    state.recording_start = Some(std::time::Instant::now());
    state.recording_stop_signal = Some(handle.stop_signal.clone());
    state.pipeline_handle = Some(handle);
  }

  tray::refresh_tray_menu(&app);
  open_recording_indicator(&app, None);

  Ok(RecordingResultDto { filepath: None, duration_secs: 0.0, format: config.recording_format })
}

/// 开始区域录制（从覆盖层调用，录制指定区域内容）
#[tauri::command]
pub async fn start_region_recording(
  app: AppHandle,
  x: u32,
  y: u32,
  width: u32,
  height: u32,
  indicator_x: Option<f64>,
  indicator_y: Option<f64>,
) -> Result<(), AppError> {
  let config = {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    if state.is_annotating || state.is_recording {
      return Ok(());
    }
    // 提前设置录制标志，防止快速调用导致重复启动
    // 错误时清除此标志
    state.is_recording = true;
    // 清除捕获标志：覆盖层保持打开但切换到录制边界模式
    state.is_capturing = false;
    state.config.clone()
  };

  // 覆盖层跨越整个虚拟桌面，因此(x, y)是相对于覆盖层左上角（=桌面边界原点）的物理像素偏移
  let bounds = capture::get_desktop_bounds()?;

  // 立即隐藏覆盖层，以便xcap捕获真实屏幕内容而非覆盖层
  if let Some(overlay) = app.get_webview_window("overlay") {
    overlay.hide().ok();
  }

  // Windows: 使用 xcap 显示器查找包含的显示设备
  let (region, capture_source) = {
    let monitors = xcap::Monitor::all().map_err(|e| AppError::Recording(format!("Failed to enumerate monitors: {e}")))?;
    if monitors.is_empty() {
      return Err(AppError::Recording("No monitors found".to_string()));
    }

    let abs_x = x as i32 + bounds.x;
    let abs_y = y as i32 + bounds.y;
    let abs_r = abs_x + width as i32;
    let abs_b = abs_y + height as i32;

    let mut single_monitor: Option<usize> = None;
    for (i, m) in monitors.iter().enumerate() {
      let mx = m.x().unwrap_or(0);
      let my = m.y().unwrap_or(0);
      let mw = m.width().unwrap_or(0) as i32;
      let mh = m.height().unwrap_or(0) as i32;
      if abs_x >= mx && abs_y >= my && abs_r <= mx + mw && abs_b <= my + mh {
        single_monitor = Some(i);
        break;
      }
    }

    if let Some(idx) = single_monitor {
      // 使用 xcap 的 capture_image() 捕获整屏，然后裁剪到指定区域
      // xcap 坐标系是显示器相对坐标 (overlay 坐标)
      let mon = &monitors[idx];
      let mon_x = mon.x().unwrap_or(0);
      let mon_y = mon.y().unwrap_or(0);

      // 转换为显示器相对坐标：overlay坐标 - 显示器位置
      // 这样 capture_loop 中的裁剪操作才能正确定位到捕获图像上的区域
      let rel_x = x.saturating_sub(mon_x as u32);
      let rel_y = y.saturating_sub(mon_y as u32);

      eprintln!("recording: SingleMonitor[{}] overlay=({},{} {}x{}) monitor_pos=({},{}) relative=({},{} {}x{})",
        idx, x, y, width, height, mon_x, mon_y, rel_x, rel_y, width, height);
      (
        crate::recording::RecordingRegion { x: rel_x, y: rel_y, width, height },
        crate::recording::CaptureSource::SingleMonitor(idx),
      )
    } else {
      // 跨显示器区域（回退到全桌面捕获）
      eprintln!("recording: cross-monitor (fallback) overlay=({},{} {}x{}) abs=({},{} -> {},{})",
        x, y, width, height, abs_x, abs_y, abs_r, abs_b);
      (
        crate::recording::RecordingRegion { x, y, width, height },
        crate::recording::CaptureSource::FullDesktop,
      )
    }
  };

  // 构建管道配置，失败时重置录制标志
  let pipeline_config = match build_pipeline_config(&config, Some(region.clone()), capture_source) {
    Ok(c) => c,
    Err(e) => {
      app.state::<Mutex<AppState>>().lock_or_recover().is_recording = false;
      return Err(e);
    }
  };
  // 启动录制管道，失败时重置录制标志
  let handle = match crate::recording::pipeline::start_pipeline(pipeline_config) {
    Ok(h) => h,
    Err(e) => {
      app.state::<Mutex<AppState>>().lock_or_recover().is_recording = false;
      return Err(e);
    }
  };

  {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    state.recording_region = Some(region);
    state.recording_start = Some(std::time::Instant::now());
    state.recording_stop_signal = Some(handle.stop_signal.clone());
    state.pipeline_handle = Some(handle);
  }

  tray::refresh_tray_menu(&app);

  // 将录制指示器定位在选择区域的左上角
  // indicator_x/Y 是覆盖层内的 CSS 像素偏移，覆盖层从桌面边界原点开始
  let indicator_pos = match (indicator_x, indicator_y) {
    (Some(ix), Some(iy)) => Some((bounds.x as f64 + ix, bounds.y as f64 + iy)),
    _ => None,
  };
  open_recording_indicator(&app, indicator_pos);

  Ok(())
}

/// 停止当前录制并保存文件
#[tauri::command]
pub async fn stop_recording(app: AppHandle) -> Result<RecordingResultDto, AppError> {
  let (was_recording, elapsed, format, pipeline, copy_to_clip) = {
    let s = app.state::<Mutex<AppState>>();
    let mut state = s.lock_or_recover();
    let was = state.is_recording;
    let elapsed = state.recording_start
      .map(|t| t.elapsed().as_secs_f64())
      .unwrap_or(0.0);
    let format = state.config.recording_format.clone();
    let pipeline = state.pipeline_handle.take();
    let copy_clip = state.config.clipboard_action == "image";

    state.is_recording = false;
    state.recording_stop_signal = None;
    state.recording_region = None;
    state.recording_start = None;
    (was, elapsed, format, pipeline, copy_clip)
  };

  if !was_recording {
    return Err(AppError::Recording("Not currently recording".to_string()));
  }

  // 关闭录制边界覆盖层（如果仍然打开）
  if let Some(overlay) = app.get_webview_window("overlay") {
    overlay.destroy().ok();
  }
  tray::refresh_tray_menu(&app);

  // 在阻塞线程上等待管道完成（它连接两个线程）
  // 指示器窗口通过轮询自动关闭（检测到 is_recording=false）
  let output_path = if let Some(handle) = pipeline {
    let result = tauri::async_runtime::spawn_blocking(move || {
      handle.stop_and_wait()
    }).await.map_err(|e| AppError::Recording(format!("Pipeline join failed: {e}")))?;
    match result {
      Ok(path) => {
        let exists = path.exists();
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        eprintln!("recording: stop_and_wait returned path={:?} exists={} size={}", path, exists, size);
        // 添加到截图历史记录
        let s = app.state::<Mutex<AppState>>();
        let mut state = s.lock_or_recover();
        state.add_to_history(path.clone());
        state.last_saved_path = Some(path.clone());
        drop(state);
        tray::refresh_tray_menu(&app);
        // 复制录制文件到剪贴板（类似于对文件按 Ctrl+C）
        if copy_to_clip {
          if let Err(e) = capture::copy_file_to_clipboard(&path) {
            eprintln!("Failed to copy recording to clipboard: {e}");
          }
        }
        notify_recording(&app, &path);
        Some(path.to_string_lossy().to_string())
      }
      Err(e) => {
        eprintln!("recording: pipeline error: {e}");
        // 错误时仍需清理窗口
        close_recording_indicator(&app);
        overlay::hide_recording_border();
        return Err(e);
      }
    }
  } else {
    None
  };

  // 录制停止时立即隐藏录制边框
  overlay::hide_recording_border();

  // 指示器窗口自行管理生命周期（显示"已保存"约4秒后销毁）
  // 安全措施：如果 JS 未能关闭它，Rust 在6秒后清理
  let app2 = app.clone();
  tauri::async_runtime::spawn(async move {
    let _ = tauri::async_runtime::spawn_blocking(|| {
      std::thread::sleep(std::time::Duration::from_secs(6));
    }).await;
    close_recording_indicator(&app2);
    overlay::hide_recording_border();
  });

  Ok(RecordingResultDto {
    filepath: output_path,
    duration_secs: elapsed,
    format,
  })
}

/// 获取当前录制状态（用于指示器窗口）
#[tauri::command]
pub fn get_recording_state(app: AppHandle) -> RecordingStateDto {
  let s = app.state::<Mutex<AppState>>();
  let state = s.lock_or_recover();
  let saved = if !state.is_recording {
    state.last_saved_path.as_ref().map(|p| p.to_string_lossy().to_string())
  } else {
    None
  };
  RecordingStateDto {
    is_recording: state.is_recording,
    elapsed_secs: state.recording_start
      .map(|t| t.elapsed().as_secs_f64())
      .unwrap_or(0.0),
    format: state.config.recording_format.clone(),
    saved_filepath: saved,
  }
}
