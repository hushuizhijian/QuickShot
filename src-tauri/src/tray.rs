use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{
  AppHandle, Manager,
  menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder},
  tray::TrayIconBuilder,
};

use crate::state::{AppState, LockRecover};

fn format_hotkey_display(raw: &str) -> String {
  // Windows: 显示 Ctrl 而非 CmdOrCtrl
  raw.replace("CmdOrCtrl", "Ctrl").replace("Backquote", "`")
}

pub fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
  let config = app.state::<Mutex<AppState>>().lock_or_recover().config.clone();
  let menu = build_tray_menu(app, &[], &[], &config)?;

  let mut tray = TrayIconBuilder::with_id("main");
  if let Some(icon) = app.default_window_icon() {
    tray = tray.icon(icon.clone());
  }
  tray.menu(&menu)
    .tooltip("胡氏屏保")
    .show_menu_on_left_click(true)
    .on_tray_icon_event(|_tray, _event| {
      // Menu shows on both left and right click (Tauri default).
      // Settings is accessible from the menu.
    })
    .on_menu_event(move |app, event| {
      match event.id().as_ref() {
        "capture_region" => {
          crate::commands::delayed_region_capture(&app);
        }
        "capture_window" => {
          crate::commands::delayed_window_capture(&app);
        }
        "capture_fullscreen" => {
          crate::commands::delayed_fullscreen_capture(&app);
        }
        "record_screen" => {
          let app = app.clone();
          tauri::async_runtime::spawn(async move {
            if let Err(e) = crate::commands::toggle_recording(app).await {
              eprintln!("Recording toggle failed: {e}");
            }
          });
        }
        "record_region" => {
          if let Err(e) = crate::overlay::open_overlay_with_mode(&app, "record_region") {
            eprintln!("Record region overlay failed: {e}");
          }
        }
        "stop_recording" => {
          let app = app.clone();
          tauri::async_runtime::spawn(async move {
            if let Err(e) = crate::commands::stop_recording(app).await {
              eprintln!("Stop recording failed: {e}");
            }
          });
        }
        "start_annotation" => {
          let app = app.clone();
          tauri::async_runtime::spawn(async move {
            if let Err(e) = crate::commands::start_annotation(app).await {
              eprintln!("Start annotation failed: {e}");
            }
          });
        }
        "show_floating_panel" => {
          crate::commands::show_floating_panel(app.clone());
        }
        "ocr_region" => {
          crate::commands::delayed_ocr_capture(&app);
        }
        // upload_N items are handled in the catch-all below
        "annotate_file" => {
          let app = app.clone();
          tauri::async_runtime::spawn(async move {
            use tauri_plugin_dialog::DialogExt;
            if let Some(path) = app.dialog().file()
              .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
              .blocking_pick_file()
            {
              if let Err(e) = crate::commands::annotate_file_from_path(&app, &std::path::PathBuf::from(path.to_string())) {
                eprintln!("Annotate file failed: {e}");
              }
            }
          });
        }
        "mode_live" | "mode_freeze" => {
          let new_mode = if event.id().as_ref() == "mode_live" { "live" } else { "freeze" };
          {
            let s = app.state::<Mutex<AppState>>();
            let mut state = s.lock_or_recover();
            state.config.capture_mode = new_mode.to_string();
            crate::config::save_config(&app, &state.config).ok();
          }
          refresh_tray_menu(&app);
        }
        "delay_0" | "delay_1" | "delay_2" | "delay_3" | "delay_5" | "delay_10" => {
          let val: u32 = event.id().as_ref().strip_prefix("delay_").unwrap().parse().unwrap();
          {
            let s = app.state::<Mutex<AppState>>();
            let mut state = s.lock_or_recover();
            state.config.capture_delay = val;
            crate::config::save_config(&app, &state.config).ok();
          }
          refresh_tray_menu(&app);
        }
        "settings" => {
          crate::commands::show_settings_window(&app);
        }
        "exit" => {
          app.exit(0);
        }
        id => {
          // 框架自动添加的 chatbox.more 菜单项 - 忽略点击事件
          // 注意: 这是 Tauri 2 tray-icon 框架在 Windows 上自动添加的，无法从代码中删除
          if id.contains("chatbox") {
            return;
          }

          // History items: "history_0", "history_1", etc.
          if let Some(suffix) = id.strip_prefix("history_") {
            if let Ok(idx) = suffix.parse::<usize>() {
              let s = app.state::<Mutex<AppState>>();
              let state = s.lock_or_recover();
              if let Some(path) = state.capture_history.get(idx) {
                open_in_explorer(path);
              }
            }
          }
        }
      }
    })
    .build(app)?;

  Ok(())
}

pub fn build_tray_menu(
  app: &AppHandle,
  history: &[PathBuf],
  _image_names: &[String],
  config: &crate::config::AppConfig,
) -> Result<tauri::menu::Menu<tauri::Wry>, Box<dyn std::error::Error>> {
  let mut builder = MenuBuilder::new(app);

  // Capture submenu
  let capture_sub = SubmenuBuilder::with_id(app, "capture_menu", "截图")
    .item(&MenuItemBuilder::with_id("capture_region",
      &format!("区域  ({})", format_hotkey_display(&config.hotkey_region))).build(app)?)
    .item(&MenuItemBuilder::with_id("capture_window",
      &format!("窗口  ({})", format_hotkey_display(&config.hotkey_window))).build(app)?)
    .item(&MenuItemBuilder::with_id("capture_fullscreen",
      &format!("全屏  ({})", format_hotkey_display(&config.hotkey_fullscreen))).build(app)?)
    .item(&MenuItemBuilder::with_id("ocr_region",
      &format!("文字识别  ({})", format_hotkey_display(&config.hotkey_ocr))).build(app)?)
    .build()?;
  builder = builder.item(&capture_sub);

  // Record submenu
  let is_recording = app.state::<Mutex<AppState>>().lock_or_recover().is_recording;
  let record_sub = if is_recording {
    SubmenuBuilder::with_id(app, "record_menu", "录制")
      .item(&MenuItemBuilder::with_id("stop_recording", "停止录制").build(app)?)
      .build()?
  } else {
    SubmenuBuilder::with_id(app, "record_menu", "录制")
      .item(&MenuItemBuilder::with_id("record_region",
        &format!("区域  ({})", format_hotkey_display(&config.hotkey_record))).build(app)?)
      .item(&MenuItemBuilder::with_id("record_screen", "全屏").build(app)?)
      .build()?
  };
  builder = builder.item(&record_sub);

  // 批注 — 独立主菜单项：全屏截图并打开批注画布
  builder = builder.item(&MenuItemBuilder::with_id("start_annotation", "批注").build(app)?);

  // 悬浮窗 — 独立主菜单项：召唤可移动的迷你操作面板
  builder = builder.item(&MenuItemBuilder::with_id("show_floating_panel", "悬浮窗").build(app)?);

  // Capture Mode submenu
  let is_live = config.capture_mode == "live";
  let mode_sub = SubmenuBuilder::with_id(app, "mode_menu", "截图模式")
    .item(&MenuItemBuilder::with_id("mode_live",
      &format!("{} 实时", if is_live { "●" } else { "○" })).build(app)?)
    .item(&MenuItemBuilder::with_id("mode_freeze",
      &format!("{} 冻结", if !is_live { "●" } else { "○" })).build(app)?)
    .build()?;
  builder = builder.item(&mode_sub);

  // Capture Delay submenu
  let delay = config.capture_delay;
  let dot = |val: u32| if delay == val { "●" } else { "○" };
  let delay_sub = SubmenuBuilder::with_id(app, "delay_menu", "截图延迟")
    .item(&MenuItemBuilder::with_id("delay_0", &format!("{} 无", dot(0))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_1", &format!("{} 1秒", dot(1))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_2", &format!("{} 2秒", dot(2))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_3", &format!("{} 3秒", dot(3))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_5", &format!("{} 5秒", dot(5))).build(app)?)
    .item(&MenuItemBuilder::with_id("delay_10", &format!("{} 10秒", dot(10))).build(app)?)
    .build()?;
  builder = builder.item(&delay_sub);

  // Recent captures submenu
  if !history.is_empty() {
    let mut recent = SubmenuBuilder::with_id(app, "recent_menu", "最近");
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
    builder = builder.item(&recent.build()?);
  }

  builder = builder.item(&PredefinedMenuItem::separator(app)?);

  builder = builder.item(&MenuItemBuilder::with_id("annotate_file", "标注文件...").build(app)?);
  builder = builder.item(&MenuItemBuilder::with_id("settings", "设置").build(app)?);
  builder = builder.item(&MenuItemBuilder::with_id("exit", "退出").build(app)?);

  Ok(builder.build()?)
}

pub fn refresh_tray_menu(app: &AppHandle) {
  let (history, image_names, config) = {
    let s = app.state::<Mutex<AppState>>();
    let state = s.lock_or_recover();
    let history: Vec<PathBuf> = state.capture_history.iter().cloned().collect();
    let image_names: Vec<String> = state.image_history.iter().map(|(name, _)| name.clone()).collect();
    let config = crate::config::AppConfig {
      hotkey_region: state.config.hotkey_region.clone(),
      hotkey_window: state.config.hotkey_window.clone(),
      hotkey_fullscreen: state.config.hotkey_fullscreen.clone(),
      hotkey_ocr: state.config.hotkey_ocr.clone(),
      hotkey_record: state.config.hotkey_record.clone(),
      capture_mode: state.config.capture_mode.clone(),
      capture_delay: state.config.capture_delay,
      ..Default::default()
    };
    (history, image_names, config)
  };
  if let Ok(menu) = build_tray_menu(app, &history, &image_names, &config) {
    if let Some(tray) = app.tray_by_id("main") {
      if let Err(e) = tray.set_menu(Some(menu)) {
        eprintln!("Failed to update tray menu: {e}");
      }
    }
  }
}

pub fn open_in_explorer(path: &PathBuf) {
  #[cfg(target_os = "windows")]
  {
    // Use raw_arg so the /select, and path are passed as one token to explorer
    // without extra quoting from Rust's Command::arg().
    use std::os::windows::process::CommandExt;
    std::process::Command::new("explorer")
      .raw_arg(format!("/select,\"{}\"", path.display()))
      .spawn()
      .map_err(|e| eprintln!("Failed to open explorer: {e}"))
      .ok();
  }
}
