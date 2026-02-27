
use dioxus::prelude::*;

#[component]
pub fn PipelineVisualizer(image_src: String, raw_bytes: Vec<u8>) -> Element {
    let mut active_step = use_signal(|| 0); // 0: Geo, 1: Darkfield, 2: Flatfield, 3: Scaling

    rsx! {
        div { class: "pipeline-container", style: "display: flex; flex-direction: column; height: 100%; padding-top: 60px;",
            // Pipeline Steps Navigation
            div { class: "pipeline-nav", style: "display: flex; border-bottom: 1px solid #e2e8f0; padding: 0.5rem;",
                StepButton { label: "0. Geometric", active: active_step() == 0, onclick: move |_| active_step.set(0) }
                StepButton { label: "1. Darkfield", active: active_step() == 1, onclick: move |_| active_step.set(1) }
                StepButton { label: "2. Flatfield", active: active_step() == 2, onclick: move |_| active_step.set(2) }
                StepButton { label: "3. Scaling", active: active_step() == 3, onclick: move |_| active_step.set(3) }
            }

            // Main Visualization Area
            div { class: "pipeline-content", style: "flex: 1; overflow-y: auto; padding: 1rem; position: relative;",
                match active_step() {
                    0 => rsx! { GeometricStep { original_src: image_src.clone(), raw_bytes: raw_bytes.clone() } },
                    1 => rsx! { PlaceholderStep { title: "Darkfield Correction", description: "Coming soon..." } },
                    2 => rsx! { PlaceholderStep { title: "Flatfield Correction", description: "Coming soon..." } },
                    3 => rsx! { PlaceholderStep { title: "Scaling", description: "Coming soon..." } },
                    _ => rsx! { "Unknown Step" }
                }
            }
        }
    }
}

#[component]
fn StepButton(label: String, active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let style = if active {
        "background: #eff6ff; color: #2563eb; border: 1px solid #bfdbfe; font_weight: 600;"
    } else {
        "background: transparent; color: #64748b; border: 1px solid transparent; hover: bg-slate-50;"
    };
    
    rsx! {
        button {
            style: "padding: 0.5rem 1rem; margin-right: 0.5rem; border-radius: 0.375rem; font-size: 0.875rem; cursor: pointer; transition: all 0.2s; {style}",
            onclick: onclick,
            "{label}"
        }
    }
}

#[component]
fn PlaceholderStep(title: String, description: String) -> Element {
    rsx! {
        div { class: "step-container", style: "display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: 400px; color: #64748b; background: #f8fafc; border: 1px dashed #cbd5e1; border-radius: 0.5rem; margin: 1rem 0;",
            h2 { style: "font-size: 1.25rem; font-weight: 600; margin-bottom: 0.5rem; color: #334155;", "{title}" }
            p { style: "font-size: 0.875rem;", "{description}" }
        }
    }
}

// --- Step 0: Geometric Correction ---
#[component]
fn GeometricStep(original_src: String, raw_bytes: Vec<u8>) -> Element {
    // We start by attempting to load the camera config from disk
    let initial_config = std::fs::read_to_string("camera_config.json")
        .ok()
        .and_then(|s| serde_json::from_str::<crate::geometric_correction::CameraConfig>(&s).ok())
        .unwrap_or(crate::geometric_correction::CameraConfig {
            camera_matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            dist_coeffs: vec![0.0; 5],
        });

    let mut config = use_signal(|| initial_config);
    let mut show_original = use_signal(|| true);
    
    // The corrected image data URL
    let mut corrected_src = use_signal(|| Option::<String>::None);
    // Loading state for UI feedback
    let mut is_processing = use_signal(|| false);

    let handle_apply = move |_| {
        let current_config = config().clone();
        let bytes = raw_bytes.clone();
        is_processing.set(true);
        
        spawn(async move {
            match crate::geometric_correction::undistort_image_bytes(&bytes, &current_config) {
                Ok(final_bytes) => {
                    use base64::prelude::*;
                    let base64 = BASE64_STANDARD.encode(&final_bytes);
                    let data_url = format!("data:image/png;base64,{}", base64);
                    corrected_src.set(Some(data_url));
                    show_original.set(false);
                },
                Err(e) => {
                    eprintln!("Geometric correction failed: {:?}", e);
                }
            }
            is_processing.set(false);
        });
    };

    let active_src = if show_original() {
        original_src.clone()
    } else {
        corrected_src().unwrap_or(original_src.clone())
    };

    rsx! {
        div { class: "step-container", style: "display: flex; gap: 1rem; flex-direction: column;",
            div { class: "controls-bar", style: "display: flex; gap: 1rem; flex-wrap: wrap; background: #f8fafc; padding: 1rem; border-radius: 0.5rem; border: 1px solid #e2e8f0;",
                // Camera Matrix Inputs
                div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                    span { style: "font-weight: 600; font-size: 0.875rem;", "Camera Matrix" }
                    div { style: "display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.25rem;",
                        for r in 0..3 {
                            for c in 0..3 {
                                input {
                                    r#type: "number",
                                    step: "any",
                                    style: "width: 80px; padding: 0.25rem; font-size: 0.875rem; border: 1px solid #cbd5e1; border-radius: 4px;",
                                    value: "{config().camera_matrix[r][c]}",
                                    oninput: move |evt| {
                                        if let Ok(val) = evt.value().parse::<f64>() {
                                            let mut new_config = config();
                                            new_config.camera_matrix[r][c] = val;
                                            config.set(new_config);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                
                // Distortion Coefficients
                div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                    span { style: "font-weight: 600; font-size: 0.875rem;", "Distortion Coefficients" }
                    div { style: "display: flex; gap: 0.25rem; flex-wrap: wrap;",
                        for (i, val) in config().dist_coeffs.iter().enumerate() {
                            input {
                                r#type: "number",
                                step: "any",
                                style: "width: 70px; padding: 0.25rem; font-size: 0.875rem; border: 1px solid #cbd5e1; border-radius: 4px;",
                                value: "{val}",
                                oninput: move |evt| {
                                    if let Ok(new_val) = evt.value().parse::<f64>() {
                                        let mut new_config = config();
                                        if i < new_config.dist_coeffs.len() {
                                            new_config.dist_coeffs[i] = new_val;
                                            config.set(new_config);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                
                div { style: "display: flex; align-items: flex-end; gap: 0.5rem;",
                    button {
                        style: "padding: 0.5rem 1rem; background: #2563eb; color: white; border: none; border-radius: 4px; font-weight: 600; cursor: pointer;",
                        onclick: handle_apply,
                        if is_processing() { "Processing..." } else { "Apply Correction" }
                    }
                    button {
                        style: "padding: 0.5rem 1rem; background: #e2e8f0; color: #475569; border: none; border-radius: 4px; font-weight: 600; cursor: pointer;",
                        onclick: move |_| show_original.set(!show_original()),
                        if show_original() { "Show Corrected" } else { "Show Original" }
                    }
                }
            }

            div { class: "viz-area", style: "position: relative; border: 1px solid #e2e8f0; border-radius: 0.5rem; overflow: hidden; background: #f1f5f9; display: flex; justify-content: center; align-items: center; min-height: 400px;",
                img { src: "{active_src}", style: "max-width: 100%; max-height: 600px; display: block;" }
                
                div { style: "position: absolute; top: 10px; left: 10px; background: rgba(0,0,0,0.7); color: white; padding: 4px 8px; border-radius: 4px; font-size: 0.75rem; font-weight: 600;",
                    if show_original() { "Original Image" } else { "Corrected Image" }
                }
            }
        }
    }
}

// --- Step 1: Masking (Edge Detection) ---
#[component]
fn MaskingStep(image_src: String) -> Element {
    let mut show_boundaries = use_signal(|| true);
    
    rsx! {
        div { class: "step-container",
            div { class: "controls-bar", style: "margin-bottom: 1rem; display: flex; gap: 1rem; align-items: center;",
                label { style: "display: flex; align-items: center; gap: 0.5rem; font-size: 0.875rem;",
                    input { 
                        r#type: "checkbox", 
                        checked: "{show_boundaries}",
                        oninput: move |evt| show_boundaries.set(evt.value() == "true")
                    }
                    "Show Lee Mask Boundaries"
                }
            }

            div { class: "viz-area", style: "position: relative; border: 1px solid #e2e8f0; border-radius: 0.5rem; overflow: hidden;",
                img { src: "{image_src}", style: "width: 100%; display: block;" }
                
                if show_boundaries() {
                    // Simulated overlay of the Lee Mask (Green lines for finger edges)
                    svg { 
                        style: "position: absolute; top: 0; left: 0; width: 100%; height: 100%; pointer-events: none;",
                        view_box: "0 0 100 100", 
                        preserve_aspect_ratio: "none",
                        // Upper boundary simulation
                        polyline {
                            points: "0,15 10,14 20,15 30,12 40,10 50,10 60,11 70,12 80,14 90,15 100,16",
                            fill: "none", stroke: "#22c55e", stroke_width: "0.5", stroke_dasharray: "1,0.5"
                        }
                        // Lower boundary simulation
                        polyline {
                            points: "0,85 10,86 20,85 30,88 40,90 50,90 60,89 70,88 80,86 90,85 100,84",
                            fill: "none", stroke: "#22c55e", stroke_width: "0.5", stroke_dasharray: "1,0.5"
                        }
                    }
                }
            }

            // Column Response Profile (Simulated)
            div { class: "chart-area", style: "margin-top: 1.5rem;",
                div { class: "chart-title", style: "font-size: 0.875rem; font-weight: 600; margin-bottom: 0.5rem; color: #475569;",
                    "Column Response (Hover to inspect)"
                }
                div { class: "mock-chart", style: "height: 100px; background: #f8fafc; border: 1px solid #e2e8f0; position: relative; display: flex; align-items: flex-end;",
                    // Just some bars to look like data
                    for i in 0..20 {
                        div { 
                            style: "flex: 1; margin: 0 1px; background: #cbd5e1; height: {((i * 7) % 80) + 10}%; transition: height 0.3s;" 
                        }
                    }
                }
            }
        }
    }
}

// --- Step 2: Alignment ---
#[component]
fn AlignmentStep(image_src: String) -> Element {
    let mut compare_mode = use_signal(|| false);

    let filter_style = if compare_mode() {
        "filter: contrast(1.5) grayscale(1);"
    } else {
        "filter: none;"
    };

    rsx! {
        div { class: "step-container",
            div { class: "controls-bar", style: "margin-bottom: 1rem; display: flex; gap: 1rem;",
                button {
                    style: "font-size: 0.875rem; padding: 0.25rem 0.5rem; border: 1px solid #cbd5e1; border-radius: 4px; background: white;",
                    onclick: move |_| compare_mode.set(!compare_mode()),
                    if compare_mode() { "Show Original" } else { "Show Equalized" }
                }
            }

            div { class: "viz-area", style: "position: relative; border: 1px solid #e2e8f0; border-radius: 0.5rem; overflow: hidden;",
                 // In real logic, this would swap the image source or apply a CSS filter
                 img { 
                    src: "{image_src}", 
                    style: "width: 100%; display: block; {filter_style}" 
                }
                 
                 // Center Axis Overlay
                 svg { 
                    style: "position: absolute; top: 0; left: 0; width: 100%; height: 100%; pointer-events: none;",
                    view_box: "0 0 100 100", 
                    preserve_aspect_ratio: "none",
                    // Center Line
                    line { x1: "0", y1: "50", x2: "100", y2: "50", stroke: "#3b82f6", stroke_width: "0.5", stroke_dasharray: "2,1" }
                    // Rotation Indicator
                    line { x1: "50", y1: "20", x2: "50", y2: "80", stroke: "#3b82f6", stroke_width: "0.2", stroke_opacity: "0.5" }
                }
            }
            
            div { class: "info-box", style: "margin-top: 1rem; font-size: 0.875rem; color: #64748b;",
                "Detected Angle: -2.4° (Corrected)"
            }
        }
    }
}

// --- Step 3: Feature Extraction (Max Curvature) ---
#[component]
fn FeaturesStep(image_src: String) -> Element {
    // 0: Mixed, 1: 0deg, 2: 90deg, 3: 45deg, 4: -45deg
    let mut view_layer = use_signal(|| 0); 



    rsx! {
        div { class: "step-container",
            div { class: "controls-bar", style: "margin-bottom: 1rem; display: flex; gap: 0.5rem; flex-wrap: wrap;",
                {[
                    (0, "Composite"),
                    (1, "0°"),
                    (2, "90°"),
                    (3, "45°"),
                    (4, "-45°"),
                ].iter().map(|(idx, label)| {
                    let bg_color = if view_layer() == *idx { "#e2e8f0" } else { "white" };
                    rsx! {
                        button {
                            style: "font-size: 0.75rem; padding: 0.25rem 0.5rem; border: 1px solid #cbd5e1; border-radius: 4px; background: {bg_color};",
                            onclick: move |_| view_layer.set(*idx),
                            "{label}"
                        }
                    }
                })}
            }

            div { class: "viz-area", style: "position: relative; border: 1px solid #e2e8f0; border-radius: 0.5rem; overflow: hidden; background: black;",
                // Base Image (keeps size consistent)
                img { src: "{image_src}", style: "width: 100%; display: block;" }
                
                // Heatmap Overlay
                div { 
                    style: "position: absolute; top: 0; left: 0; width: 100%; height: 100%; background: linear-gradient(45deg, #000000 0%, #1e1e90 40%, #ff0000 100%); opacity: 0.6; display: flex; align-items: center; justify-content: center; color: white;",
                    if view_layer() == 0 {
                         "Composite Curvature Map (Simulated)"
                    } else {
                         "Directional Derivative (Simulated)"
                    }
                }
            }
        }
    }
}

// --- Step 4: Veins (Probabilities & Binarization) ---
#[component]
fn VeinsStep(image_src: String) -> Element {
    rsx! {
        div { class: "step-container",
            div { class: "viz-area", style: "position: relative; border: 1px solid #e2e8f0; border-radius: 0.5rem; overflow: hidden;",
                img { src: "{image_src}", style: "width: 100%; display: block; opacity: 0.6;" }
                
                // Skeleton Overlay
                svg { 
                    style: "position: absolute; top: 0; left: 0; width: 100%; height: 100%; pointer-events: none;",
                    view_box: "0 0 100 100", 
                    preserve_aspect_ratio: "none",
                    // Simulated Vein Skeleton in Neon
                    path { 
                        d: "M10,40 Q30,35 50,45 T90,40 M20,60 Q40,55 60,65 T80,60 M30,50 L40,60 M60,40 L70,50", 
                        fill: "none", 
                        stroke: "#06b6d4", // Neon Cyan
                        stroke_width: "1",
                        stroke_linecap: "round"
                    }
                }
            }

            // Probability Histogram
             div { class: "chart-area", style: "margin-top: 1.5rem;",
                div { class: "chart-title", style: "font-size: 0.875rem; font-weight: 600; margin-bottom: 0.5rem; color: #475569;",
                    "Vein Probability Distribution"
                }
                div { class: "mock-histogram", style: "height: 80px; background: #f1f5f9; display: flex; align-items: flex-end; gap: 2px;",
                    for i in 0..30 {
                        div {
                            style: "flex: 1; background: #64748b; height: {((i as f64 - 15.0).powi(2) / -2.0 + 80.0)}%; border-radius: 2px 2px 0 0;"
                        }
                    }
                }
                div { class: "chart-footer", style: "display: flex; justify-content: space-between; font-size: 0.75rem; color: #94a3b8; margin-top: 4px;",
                    span { "0.0" }
                    span { "Threshold (Median)" }
                    span { "1.0" }
                }
            }
        }
    }
}
