// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
//! 从可执行文件提取系统图标，让进程列表使用真实应用图标（与 Argus 一致）。

/// 读取 exe 的 32×32 图标并转换为 egui 图像；失败时返回 None，由调用方回退到字母图标。
#[cfg(windows)]
pub fn system_icon(path: &str) -> Option<egui::ColorImage> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    let wide: Vec<u16> = std::ffi::OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let mut info = ShFileInfoW {
            h_icon: std::ptr::null_mut(),
            i_icon: 0,
            attributes: 0,
            display_name: [0; 260],
            type_name: [0; 80],
        };
        let ok = SHGetFileInfoW(
            wide.as_ptr(),
            0,
            &mut info,
            std::mem::size_of::<ShFileInfoW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if ok == 0 || info.h_icon.is_null() {
            return None;
        }

        let image = icon_to_image(info.h_icon);
        DestroyIcon(info.h_icon);
        image
    }
}

#[cfg(not(windows))]
pub fn system_icon(_path: &str) -> Option<egui::ColorImage> {
    None
}

#[cfg(windows)]
unsafe fn icon_to_image(icon: *mut std::ffi::c_void) -> Option<egui::ColorImage> {
    use std::ffi::c_void;

    let mut icon_info = IconInfo {
        f_icon: 0,
        x_hotspot: 0,
        y_hotspot: 0,
        hbm_mask: std::ptr::null_mut(),
        hbm_color: std::ptr::null_mut(),
    };
    if GetIconInfo(icon, &mut icon_info) == 0 || icon_info.hbm_color.is_null() {
        return None;
    }

    let mut bitmap = Bitmap::default();
    let got = GetObjectW(
        icon_info.hbm_color,
        std::mem::size_of::<Bitmap>() as i32,
        &mut bitmap as *mut Bitmap as *mut c_void,
    );
    if got == 0 || bitmap.width <= 0 || bitmap.height <= 0 {
        if !icon_info.hbm_color.is_null() {
            DeleteObject(icon_info.hbm_color);
        }
        if !icon_info.hbm_mask.is_null() {
            DeleteObject(icon_info.hbm_mask);
        }
        return None;
    }

    let width = bitmap.width as usize;
    let height = bitmap.height as usize;
    let mut pixels = vec![0u8; width * height * 4];

    let header = BitmapInfoHeader {
        size: std::mem::size_of::<BitmapInfoHeader>() as u32,
        width: bitmap.width,
        height: -(bitmap.height),
        planes: 1,
        bit_count: 32,
        compression: 0,
        size_image: 0,
        x_pels: 0,
        y_pels: 0,
        clr_used: 0,
        clr_important: 0,
    };
    let mut bitmap_info = BitmapInfo {
        header,
        colors: [0; 3],
    };

    let dc = GetDC(std::ptr::null_mut());
    let lines = GetDIBits(
        dc,
        icon_info.hbm_color,
        0,
        bitmap.height as u32,
        pixels.as_mut_ptr() as *mut c_void,
        &mut bitmap_info,
        0,
    );
    ReleaseDC(std::ptr::null_mut(), dc);

    if !icon_info.hbm_color.is_null() {
        DeleteObject(icon_info.hbm_color);
    }
    if !icon_info.hbm_mask.is_null() {
        DeleteObject(icon_info.hbm_mask);
    }
    if lines == 0 {
        return None;
    }

    // BGRA → RGBA；若图标没有 alpha 通道，则用掩码位图判断透明区域。
    let mut has_alpha = false;
    for index in (3..pixels.len()).step_by(4) {
        if pixels[index] != 0 {
            has_alpha = true;
            break;
        }
    }
    if !has_alpha {
        for index in (3..pixels.len()).step_by(4) {
            pixels[index] = 255;
        }
    }
    for index in (0..pixels.len()).step_by(4) {
        pixels.swap(index, index + 2);
    }
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [width, height],
        &pixels,
    ))
}

#[cfg(windows)]
#[repr(C)]
struct ShFileInfoW {
    h_icon: *mut std::ffi::c_void,
    i_icon: i32,
    attributes: u32,
    display_name: [u16; 260],
    type_name: [u16; 80],
}

#[cfg(windows)]
#[repr(C)]
struct IconInfo {
    f_icon: i32,
    x_hotspot: u32,
    y_hotspot: u32,
    hbm_mask: *mut std::ffi::c_void,
    hbm_color: *mut std::ffi::c_void,
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct Bitmap {
    bm_type: i32,
    width: i32,
    height: i32,
    width_bytes: i32,
    planes: u16,
    bits_pixel: u16,
    bits: *mut std::ffi::c_void,
}

#[cfg(windows)]
#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_pels: i32,
    y_pels: i32,
    clr_used: u32,
    clr_important: u32,
}

#[cfg(windows)]
#[repr(C)]
struct BitmapInfo {
    header: BitmapInfoHeader,
    colors: [u32; 3],
}

#[cfg(windows)]
const SHGFI_ICON: u32 = 0x0000_0100;
#[cfg(windows)]
const SHGFI_LARGEICON: u32 = 0x0000_0000;

#[cfg(windows)]
#[link(name = "shell32")]
extern "system" {
    fn SHGetFileInfoW(
        path: *const u16,
        attributes: u32,
        info: *mut ShFileInfoW,
        size: u32,
        flags: u32,
    ) -> usize;
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn DestroyIcon(icon: *mut std::ffi::c_void) -> i32;
    fn GetIconInfo(icon: *mut std::ffi::c_void, info: *mut IconInfo) -> i32;
    fn GetDC(window: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn ReleaseDC(window: *mut std::ffi::c_void, dc: *mut std::ffi::c_void) -> i32;
}

#[cfg(windows)]
#[link(name = "gdi32")]
extern "system" {
    fn GetObjectW(object: *mut std::ffi::c_void, size: i32, out: *mut std::ffi::c_void) -> i32;
    fn GetDIBits(
        dc: *mut std::ffi::c_void,
        bitmap: *mut std::ffi::c_void,
        start: u32,
        lines: u32,
        bits: *mut std::ffi::c_void,
        info: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    fn DeleteObject(object: *mut std::ffi::c_void) -> i32;
}
