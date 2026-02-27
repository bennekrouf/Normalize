use dioxus::prelude::*;
pub mod geometric_correction;
mod pipeline_viz;
use pipeline_viz::PipelineVisualizer;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    use dioxus::desktop::{Config, WindowBuilder, LogicalSize};
    
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let config = Config::new().with_window(
        WindowBuilder::new()
            .with_title("Image Standardisation")
            .with_inner_size(LogicalSize::new(500.0, 1000.0))
            .with_focused(true)
            .with_always_on_top(false)
            .with_decorations(true)
            .with_transparent(false),
    );

    LaunchBuilder::desktop().with_cfg(config).launch(App);
}

#[component]
fn App() -> Element {
    let mut show_settings = use_signal(|| false);

    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        
        div { class: "flex flex-col h-full",
            Header { show_settings }
            MainContent {}
        }
        
        if show_settings() {
            SettingsModal { show_settings }
        }
    }
}

#[component]
fn Header(show_settings: Signal<bool>) -> Element {
    rsx! {
        header { class: "app-header",
            div { class: "app-title",
                // SVG Icon could go here
                span { "✨ Image Standardisation" }
            }
            button { 
                class: "icon-btn", 
                title: "Settings",
                onclick: move |_| show_settings.set(true),
                // Simple SVG Gear Icon
                svg {
                    width: "20",
                    height: "20",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    path { d: "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.1a2 2 0 0 1-1-1.74v-.47a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" }
                    circle { cx: "12", cy: "12", r: "3" }
                }
            }
        }
    }
}

#[component]
fn MainContent() -> Element {
    // State to hold the uploaded image URL and raw bytes
    let mut image_src = use_signal(|| Option::<String>::None);
    let mut raw_bytes = use_signal(|| Option::<Vec<u8>>::None);

    rsx! {
        main { class: "main-content",
            // LEFT PANEL: Upload / Source
            div { class: "panel",
                div { class: "panel-header", "Source Image" }
                
                if let Some(src) = image_src() {
                    img {
                         src: "{src}",
                        class: "image-preview",
                        // Click to reset/re-upload (optional user experience)
                        onclick: move |_| {
                            image_src.set(None);
                            raw_bytes.set(None);
                        }
                    }
                } else {
                    // Upload Zone
                    label { class: "upload-zone",
                        input {
                            r#type: "file",
                            accept: "image/*",
                            hidden: true,
                            onchange: move |evt| {
                                if let Some(file_engine) = &evt.files() {
                                    let files = file_engine.files();
                                    if let Some(file) = files.first() {
                                        let file_engine = file_engine.clone();
                                        let file_name = file.clone();
                                        
                                        spawn(async move {
                                            if let Some(bytes) = file_engine.read_file(&file_name).await {
                                                use base64::prelude::*;
                                                
                                                // Store the original bytes directly
                                                raw_bytes.set(Some(bytes.clone()));

                                                let base64 = BASE64_STANDARD.encode(&bytes);
                                                let mime = "image/png"; // simplistic assumption or detection
                                                let data_url = format!("data:{};base64,{}", mime, base64);
                                                image_src.set(Some(data_url));
                                            }
                                        });
                                    }
                                }
                            }
                        }
                        div { class: "upload-icon", "📂" }
                        div { class: "upload-text", "Click or Drag to Upload" }
                        div { class: "upload-subtext", "Supports PNG, JPG" }
                        
                        // Recent Files Section
                        div { class: "recent-files",
                            div { class: "recent-title", "Recently Opened" }
                            // Mock recent files
                             div { 
                                class: "recent-item",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    let dummy_transparent_base64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
                                    use base64::prelude::*;
                                    let dummy_bytes = BASE64_STANDARD.decode(dummy_transparent_base64).unwrap();
                                    raw_bytes.set(Some(dummy_bytes));
                                    image_src.set(Some(format!("data:image/png;base64,{}", dummy_transparent_base64)));
                                },
                                span { "📄" }
                                span { "sample_scan_001.png" }
                            }
                            div { class: "recent-item",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                },
                                span { "📄" }
                                span { "calibration_test_A.jpg" }
                            }
                        }
                    }
                }
            }

            // RIGHT PANEL: Result
            div { class: "panel",
                div { class: "panel-header", "Calibration Result" }
                
                if let (Some(src), Some(bytes)) = (image_src(), raw_bytes()) {
                    PipelineVisualizer { image_src: src, raw_bytes: bytes }
                } else {
                     div { class: "placeholder-content",
                        svg {
                            width: "48",
                            height: "48",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "1",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            path { d: "M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7" }
                            line { x1: "16", y1: "5", x2: "22", y2: "5" }
                            line { x1: "19", y1: "2", x2: "19", y2: "8" }
                            circle { cx: "9", cy: "9", r: "2" }
                            path { d: "m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21" }
                        }
                        span { "Upload an image to see the pipeline processing steps." }
                    }
                }
            }
        }
    }
}

#[component]
fn SettingsModal(show_settings: Signal<bool>) -> Element {
    let mut active_tab = use_signal(|| 0); // 0: Parameters, 1: Info
    let cpu_cores = use_resource(move || async move {
        std::process::Command::new("sysctl")
            .arg("-n")
            .arg("hw.ncpu")
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "N/A".to_string())
    });

    let tab_content = if active_tab() == 0 {
        rsx! {
            div { class: "form-group",
                label { class: "form-label", "Exposure (µs)" }
                input { 
                    class: "form-input", 
                    r#type: "number",
                    value: "30000" 
                }
            }
            
            div { class: "form-group",
                label { class: "form-label", "LED Power (0-127)" }
                input { 
                    class: "form-input", 
                    r#type: "number",
                    min: "0",
                    max: "127",
                    value: "18" 
                }
            }
        }
    } else {
        rsx! {
            div { class: "form-group",
                label { class: "form-label", "Resolution" }
                input { 
                    class: "form-input", 
                    value: "376 x 240", 
                    readonly: true 
                }
            }

            div { class: "form-group",
                label { class: "form-label", "CPU Cores" }
                input { 
                    class: "form-input", 
                    value: "{cpu_cores.value().cloned().unwrap_or_else(|| \"Loading...\".to_string())}", 
                    readonly: true 
                }
            }
        }
    };

    let tab0_style = if active_tab() == 0 { 
        "padding: 0.75rem 1rem; cursor: pointer; border-bottom: 2px solid #2563eb; color: #2563eb; font-weight: 600;" 
    } else { 
        "padding: 0.75rem 1rem; cursor: pointer; border-bottom: 2px solid transparent; color: #64748b; font-weight: normal;" 
    };

    let tab1_style = if active_tab() == 1 { 
        "padding: 0.75rem 1rem; cursor: pointer; border-bottom: 2px solid #2563eb; color: #2563eb; font-weight: 600;" 
    } else { 
        "padding: 0.75rem 1rem; cursor: pointer; border-bottom: 2px solid transparent; color: #64748b; font-weight: normal;" 
    };

    rsx! {
        div { class: "modal-overlay",
            onclick: move |_| show_settings.set(false),
            div { class: "modal-content",
                onclick: move |evt| evt.stop_propagation(),
                div { class: "modal-header",
                    span { class: "modal-title", "Settings" }
                    button { 
                        class: "icon-btn", 
                        onclick: move |_| show_settings.set(false),
                        "✕" 
                    }
                }
                
                // Tabs Header
                div { class: "tabs-header", style: "display: flex; border-bottom: 1px solid #e0e0e0; margin-bottom: 1rem;",
                    div { 
                        class: "tab-item",
                        style: "{tab0_style}",
                        onclick: move |_| active_tab.set(0),
                        "Acquisition Parameters"
                    }
                    div { 
                        class: "tab-item",
                        style: "{tab1_style}",
                        onclick: move |_| active_tab.set(1),
                        "System Information"
                    }
                }

                div { class: "modal-body",
                    {tab_content}
                }
            }
        }
    }
}
