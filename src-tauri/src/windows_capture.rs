// windows_capture.rs - Windows 屏幕捕获模块
// 使用 GDI BitBlt 替代 xcap 解决区域录制黑屏问题

use std::time::{Duration, Instant};
use image::RgbaImage;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::error::AppError;

/// 启动 Windows 平台的区域录制屏幕捕获
/// 
/// 策略：使用 GDI BitBlt 捕获指定区域的屏幕内容
/// - 接收桌面绝对坐标 (abs_x, abs_y) 和区域尺寸
pub fn start_windows_capture(
    _monitor_index: usize,
    region: Option<(u32, u32, u32, u32)>,
    fps: u32,
    stop_signal: std::sync::Arc<std::sync::atomic::AtomicBool>,
    sender: crossbeam_channel::Sender<crate::recording::pipeline::TimestampedFrame>,
) -> Result<(), AppError> {
    eprintln!("[windows-capture] Starting GDI capture with region {:?} at {}fps", region, fps);
    
    let frame_interval = Duration::from_secs_f64(1.0 / fps as f64);
    let start_time = Instant::now();
    let mut next_frame_time = start_time;
    let mut sent_count = 0u32;
    let mut dropped_count = 0u32;
    
    loop {
        if stop_signal.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!("[windows-capture] Stop signal received");
            break;
        }
        
        let now = Instant::now();
        if now < next_frame_time {
            std::thread::sleep(next_frame_time - now);
        }
        next_frame_time += frame_interval;
        
        match capture_screen_gdi(region.clone()) {
            Ok(img) => {
                let pts_ms = start_time.elapsed().as_secs_f64() * 1000.0;
                let timestamped_frame = crate::recording::pipeline::TimestampedFrame {
                    image: img,
                    pts_ms,
                };
                
                match sender.try_send(timestamped_frame) {
                    Ok(()) => sent_count += 1,
                    Err(_) => dropped_count += 1,
                }
            }
            Err(e) => {
                eprintln!("[windows-capture] Capture error: {e}");
            }
        }
    }
    
    eprintln!("[windows-capture] Capture ended (sent={} dropped={})", sent_count, dropped_count);
    Ok(())
}

/// 使用 GDI BitBlt 捕获屏幕
#[cfg(target_os = "windows")]
fn capture_screen_gdi(region: Option<(u32, u32, u32, u32)>) -> Result<RgbaImage, AppError> {
    unsafe {
        // 获取桌面窗口 DC
        let hwnd = GetDesktopWindow();
        let hdc_screen = GetDC(Some(hwnd));
        if hdc_screen.is_invalid() {
            return Err(AppError::Recording("GetDC failed".to_string()));
        }
        
        // 确定捕获区域 - 使用传入的区域坐标
        let (capture_x, capture_y, capture_w, capture_h) = if let Some((rx, ry, rw, rh)) = region {
            (rx as i32, ry as i32, rw as i32, rh as i32)
        } else {
            let screen_width = GetSystemMetrics(SM_CXSCREEN);
            let screen_height = GetSystemMetrics(SM_CYSCREEN);
            (0, 0, screen_width, screen_height)
        };
        
        eprintln!("[gdi] Capturing region: ({},{} {}x{})", capture_x, capture_y, capture_w, capture_h);
        
        // 创建内存 DC
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        if hdc_mem.is_invalid() {
            let _ = ReleaseDC(Some(hwnd), hdc_screen);
            return Err(AppError::Recording("CreateCompatibleDC failed".to_string()));
        }
        
        // 创建位图
        let hbitmap = CreateCompatibleBitmap(hdc_screen, capture_w, capture_h);
        if hbitmap.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(Some(hwnd), hdc_screen);
            return Err(AppError::Recording("CreateCompatibleBitmap failed".to_string()));
        }
        
        // 选入位图
        let old_bitmap = SelectObject(hdc_mem, hbitmap.into());
        
        // 执行 BitBlt - 从桌面的 (capture_x, capture_y) 位置复制 capture_w x capture_h 区域
        let result = BitBlt(
            hdc_mem, 0, 0, capture_w, capture_h,
            Some(hdc_screen), capture_x, capture_y,
            ROP_CODE(0x00CC0020),
        );
        
        if result.is_err() {
            SelectObject(hdc_mem, old_bitmap);
            let _ = DeleteObject(hbitmap.into());
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(Some(hwnd), hdc_screen);
            return Err(AppError::Recording(format!("BitBlt failed at ({},{})", capture_x, capture_y)));
        }
        
        // 获取位图信息头
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: capture_w,
                biHeight: -capture_h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        
        // 分配缓冲区并获取像素数据
        let buffer_size = (capture_w.abs() as usize * capture_h.abs() as usize * 4) as i32;
        let mut buffer = vec![0u8; buffer_size as usize];
        
        let lines_get = GetDIBits(
            hdc_mem, hbitmap, 0, capture_h.abs() as u32,
            Some(buffer.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        
        // 清理资源
        SelectObject(hdc_mem, old_bitmap);
        let _ = DeleteObject(hbitmap.into());
        let _ = DeleteDC(hdc_mem);
        let _ = ReleaseDC(Some(hwnd), hdc_screen);
        
        if lines_get == 0 {
            return Err(AppError::Recording("GetDIBits returned 0".to_string()));
        }
        
        // 创建 RgbaImage（GDI 返回 BGRA 格式）
        let mut img = RgbaImage::from_raw(capture_w as u32, capture_h.abs() as u32, buffer)
            .ok_or_else(|| AppError::Recording("Failed to create RgbaImage".to_string()))?;
        
        // BGRA → RGBA 颜色通道转换
        bgra_to_rgba(&mut img);
        
        Ok(img)
    }
}

/// BGRA 到 RGBA 的颜色通道转换
fn bgra_to_rgba(img: &mut RgbaImage) {
    for pixel in img.pixels_mut() {
        let channels = pixel.0;
        pixel.0[0] = channels[2]; // R = B
        pixel.0[2] = channels[0]; // B = R
    }
}
