use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebLoginOutput {
    pub ok: bool,
    pub cookie: Option<String>,
    pub cancelled: bool,
    pub error: Option<String>,
}

pub fn write_result(path: &Path, out: &WebLoginOutput) {
    if let Ok(json) = serde_json::to_string(out) {
        let _ = std::fs::write(path, json);
    }
}

#[cfg(windows)]
pub fn run_web_login_window(out_path: &Path) -> i32 {
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2_2,
        ICoreWebView2Controller, ICoreWebView2CookieList, ICoreWebView2Environment,
    };
    use webview2_com::{
        take_pwstr, CreateCoreWebView2ControllerCompletedHandler,
        CreateCoreWebView2EnvironmentCompletedHandler, GetCookiesCompletedHandler,
    };
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, HBRUSH};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
        GetMessageW, GetSystemMetrics, KillTimer, LoadCursorW, PostQuitMessage, RegisterClassW,
        SetTimer, ShowWindow, TranslateMessage, IDC_ARROW, MSG, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW,
        WINDOW_EX_STYLE, WM_DESTROY, WM_SIZE, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
    };
    use windows_core::{w, HSTRING, Interface, PCWSTR, PWSTR};

    const TIMER_CHECK_COOKIES: usize = 101;

    struct State {
        hwnd: HWND,
        out_path: PathBuf,
        controller: Option<ICoreWebView2Controller>,
        webview: Option<ICoreWebView2>,
        checking_cookies: bool,
        finished: bool,
    }

    thread_local! {
        static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    }

    fn fit_controller(hwnd: HWND, controller: &ICoreWebView2Controller) {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(hwnd, &mut rect);
            let _ = controller.SetBounds(rect);
        }
    }

    fn poll_cookies() {
        let (webview_opt, hwnd_opt) = STATE.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(st) = borrow.as_mut() else {
                return (None, None);
            };
            if st.finished || st.checking_cookies {
                return (None, None);
            }
            let Some(wv) = st.webview.clone() else {
                return (None, None);
            };
            st.checking_cookies = true;
            (Some(wv), Some(st.hwnd))
        });

        let (Some(wv), Some(hwnd)) = (webview_opt, hwnd_opt) else {
            return;
        };

        let Ok(wv2) = wv.cast::<ICoreWebView2_2>() else {
            STATE.with(|c| {
                if let Some(st) = c.borrow_mut().as_mut() {
                    st.checking_cookies = false;
                }
            });
            return;
        };

        let Ok(cookie_mgr) = (unsafe { wv2.CookieManager() }) else {
            STATE.with(|c| {
                if let Some(st) = c.borrow_mut().as_mut() {
                    st.checking_cookies = false;
                }
            });
            return;
        };

        let handler = GetCookiesCompletedHandler::create(Box::new(
            move |hr: windows_core::Result<()>, list_opt: Option<ICoreWebView2CookieList>| {
                let mut found_cookie: Option<String> = None;
                if hr.is_ok() {
                    if let Some(list) = list_opt {
                        let mut count = 0u32;
                        if unsafe { list.Count(&mut count) }.is_ok() {
                            for i in 0..count {
                                if let Ok(cookie) = unsafe { list.GetValueAtIndex(i) } {
                                    let mut name_ptr = PWSTR::null();
                                    let mut val_ptr = PWSTR::null();
                                    let name_ok = unsafe { cookie.Name(&mut name_ptr) }.is_ok();
                                    let val_ok = unsafe { cookie.Value(&mut val_ptr) }.is_ok();
                                    let name = if name_ok {
                                        take_pwstr(name_ptr)
                                    } else {
                                        String::new()
                                    };
                                    let val = if val_ok {
                                        take_pwstr(val_ptr)
                                    } else {
                                        String::new()
                                    };
                                    if name == ".ROBLOSECURITY" && val.len() >= 40 {
                                        found_cookie = Some(val);
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }

                let mut should_close = false;
                STATE.with(|cell| {
                    if let Some(st) = cell.borrow_mut().as_mut() {
                        st.checking_cookies = false;
                        if !st.finished {
                            if let Some(cookie) = found_cookie {
                                st.finished = true;
                                write_result(
                                    &st.out_path,
                                    &WebLoginOutput {
                                        ok: true,
                                        cookie: Some(cookie),
                                        cancelled: false,
                                        error: None,
                                    },
                                );
                                should_close = true;
                            }
                        }
                    }
                });

                if should_close {
                    unsafe {
                        let _ = KillTimer(Some(hwnd), TIMER_CHECK_COOKIES);
                        let _ = DestroyWindow(hwnd);
                    }
                }
                Ok(())
            },
        ));

        let call_res = unsafe { cookie_mgr.GetCookies(w!("https://www.roblox.com"), &handler) };
        if call_res.is_err() {
            STATE.with(|c| {
                if let Some(st) = c.borrow_mut().as_mut() {
                    st.checking_cookies = false;
                }
            });
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_SIZE => {
                STATE.with(|cell| {
                    if let Some(st) = cell.borrow().as_ref() {
                        if let Some(ctrl) = st.controller.as_ref() {
                            fit_controller(hwnd, ctrl);
                        }
                    }
                });
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == TIMER_CHECK_COOKIES {
                    poll_cookies();
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), TIMER_CHECK_COOKIES);
                STATE.with(|cell| {
                    if let Some(st) = cell.borrow_mut().as_mut() {
                        if !st.finished {
                            st.finished = true;
                            write_result(
                                &st.out_path,
                                &WebLoginOutput {
                                    ok: false,
                                    cookie: None,
                                    cancelled: true,
                                    error: None,
                                },
                            );
                        }
                        if let Some(ctrl) = st.controller.take() {
                            let _ = ctrl.Close();
                        }
                        st.webview = None;
                    }
                });
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let profile_dir = std::env::temp_dir().join(format!("RbxMulti_WebLogin_{}", ts));
    let _ = std::fs::create_dir_all(&profile_dir);

    let init_hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    if init_hr.is_err() {
        write_result(
            out_path,
            &WebLoginOutput {
                ok: false,
                cookie: None,
                cancelled: false,
                error: Some("Falha ao inicializar COM para o navegador integrado.".to_string()),
            },
        );
        return 1;
    }

    let hinstance = match unsafe { GetModuleHandleW(None) } {
        Ok(h) => h,
        Err(e) => {
            write_result(
                out_path,
                &WebLoginOutput {
                    ok: false,
                    cookie: None,
                    cancelled: false,
                    error: Some(format!("Erro Win32: {}", e)),
                },
            );
            unsafe { CoUninitialize() };
            return 1;
        }
    };

    let class_name = w!("RbxMultiWebLoginWnd");
    let bg_brush: HBRUSH = unsafe { CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x001B100B)) };
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance.into(),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        hbrBackground: bg_brush,
        lpszClassName: class_name,
        ..Default::default()
    };
    unsafe {
        RegisterClassW(&wc);
    }

    let win_w = 540;
    let win_h = 740;
    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1024);
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(768);
    let pos_x = (screen_w - win_w) / 2;
    let pos_y = ((screen_h - win_h) / 2).max(24);

    let hwnd = match unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("Entrar no Roblox — RbxMulti (Login Oficial)"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            pos_x,
            pos_y,
            win_w,
            win_h,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    } {
        Ok(h) => h,
        Err(e) => {
            write_result(
                out_path,
                &WebLoginOutput {
                    ok: false,
                    cookie: None,
                    cancelled: false,
                    error: Some(format!("Falha ao abrir janela de login: {}", e)),
                },
            );
            unsafe { CoUninitialize() };
            return 1;
        }
    };

    STATE.with(|cell| {
        *cell.borrow_mut() = Some(State {
            hwnd,
            out_path: out_path.to_path_buf(),
            controller: None,
            webview: None,
            checking_cookies: false,
            finished: false,
        });
    });

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        SetTimer(Some(hwnd), TIMER_CHECK_COOKIES, 800, None);
    }

    let user_data_hstr = HSTRING::from(profile_dir.as_os_str());
    let env_handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |hr: windows_core::Result<()>, env_opt: Option<ICoreWebView2Environment>| {
            if let Err(e) = hr {
                STATE.with(|cell| {
                    if let Some(st) = cell.borrow_mut().as_mut() {
                        st.finished = true;
                        write_result(
                            &st.out_path,
                            &WebLoginOutput {
                                ok: false,
                                cookie: None,
                                cancelled: false,
                                error: Some(format!(
                                    "WebView2 Runtime indisponível ({}).",
                                    e
                                )),
                            },
                        );
                    }
                });
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                return Ok(());
            }

            let Some(env) = env_opt else {
                return Ok(());
            };

            let ctrl_handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                move |hr2: windows_core::Result<()>, ctrl_opt: Option<ICoreWebView2Controller>| {
                    if let Err(e) = hr2 {
                        STATE.with(|cell| {
                            if let Some(st) = cell.borrow_mut().as_mut() {
                                st.finished = true;
                                write_result(
                                    &st.out_path,
                                    &WebLoginOutput {
                                        ok: false,
                                        cookie: None,
                                        cancelled: false,
                                        error: Some(format!("Falha ao criar WebView2: {}", e)),
                                    },
                                );
                            }
                        });
                        unsafe {
                            let _ = DestroyWindow(hwnd);
                        }
                        return Ok(());
                    }

                    if let Some(controller) = ctrl_opt {
                        fit_controller(hwnd, &controller);
                        unsafe {
                            let _ = controller.SetIsVisible(true);
                        }
                        if let Ok(webview) = unsafe { controller.CoreWebView2() } {
                            unsafe {
                                let _ = webview.Navigate(w!("https://www.roblox.com/login"));
                            }
                            STATE.with(|cell| {
                                if let Some(st) = cell.borrow_mut().as_mut() {
                                    st.controller = Some(controller);
                                    st.webview = Some(webview);
                                }
                            });
                        }
                    }
                    Ok(())
                },
            ));

            unsafe {
                let _ = env.CreateCoreWebView2Controller(hwnd, &ctrl_handler);
            }
            Ok(())
        },
    ));

    let create_res = unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            PCWSTR(user_data_hstr.as_ptr()),
            None,
            &env_handler,
        )
    };

    if let Err(e) = create_res {
        write_result(
            out_path,
            &WebLoginOutput {
                ok: false,
                cookie: None,
                cancelled: false,
                error: Some(format!(
                    "Não foi possível iniciar o WebView2 Runtime ({}).",
                    e
                )),
            },
        );
        unsafe {
            let _ = DestroyWindow(hwnd);
            CoUninitialize();
        }
        let _ = std::fs::remove_dir_all(&profile_dir);
        return 1;
    }

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }

    // Cleanup temporary isolated browser profile
    let _ = std::fs::remove_dir_all(&profile_dir);
    0
}

#[cfg(not(windows))]
pub fn run_web_login_window(out_path: &Path) -> i32 {
    write_result(
        out_path,
        &WebLoginOutput {
            ok: false,
            cookie: None,
            cancelled: false,
            error: Some("Login integrado WebView2 disponível apenas no Windows.".to_string()),
        },
    );
    1
}
