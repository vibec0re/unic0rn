use yew::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Properties, PartialEq)]
pub struct FileViewerProps {
    pub show: bool,
    pub filename: String,
    pub content: Vec<u8>,
    pub on_close: Callback<()>,
}

#[function_component(FileViewer)]
pub fn file_viewer(props: &FileViewerProps) -> Html {
    if !props.show {
        return html! {};
    }
    
    let content_str = String::from_utf8_lossy(&props.content);
    let lines: Vec<&str> = content_str.lines().collect();
    
    let on_backdrop_click = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };
    
    html! {
        <div 
            class="modal-overlay"
            onclick={on_backdrop_click}
        >
            <div 
                class="modal-content cyber-panel"
                style="max-width: 800px; width: 90%; max-height: 80vh; display: flex; flex-direction: column;"
                onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
            >
                <div style="display: flex; justify-content: space-between; align-items: center; padding: 1rem; border-bottom: 1px solid var(--grid-lines);">
                    <h2 style="color: var(--cyber-cyan); font-size: 1.2rem; font-weight: 600;">
                        {format!("📄 {}", &props.filename)}
                    </h2>
                    <button 
                        class="cyber-btn danger"
                        onclick={Callback::from({
                            let on_close = props.on_close.clone();
                            move |_: MouseEvent| on_close.emit(())
                        })}
                        style="padding: 0.25rem 0.5rem;"
                    >
                        {"[×]"}
                    </button>
                </div>
                
                <div style="flex: 1; overflow: auto; padding: 1rem; background: var(--void-black); font-family: monospace; font-size: 0.875rem;">
                    {if lines.len() > 1000 {
                        html! {
                            <div style="color: var(--warning-amber); margin-bottom: 1rem;">
                                {format!("⚠ Large file ({} lines) - showing first 1000 lines", lines.len())}
                            </div>
                        }
                    } else {
                        html! {}
                    }}
                    
                    <pre style="margin: 0; color: var(--text-primary);">
                        {lines.iter().take(1000).enumerate().map(|(i, line)| {
                            html! {
                                <div style="display: flex;">
                                    <span style="color: var(--text-muted); margin-right: 1rem; min-width: 3rem; text-align: right;">
                                        {i + 1}
                                    </span>
                                    <span style="flex: 1; white-space: pre-wrap; word-break: break-all;">
                                        {line}
                                    </span>
                                </div>
                            }
                        }).collect::<Html>()}
                    </pre>
                </div>
                
                <div style="padding: 1rem; border-top: 1px solid var(--grid-lines); display: flex; justify-content: space-between; align-items: center;">
                    <span style="color: var(--text-muted); font-size: 0.75rem;">
                        {format!("{} bytes | {} lines", props.content.len(), lines.len())}
                    </span>
                    <button
                        class="cyber-btn"
                        onclick={{
                            let filename = props.filename.clone();
                            let content = props.content.clone();
                            Callback::from(move |_| {
                                gloo::console::log!("Download button clicked for", &filename);
                                // TODO: Implement download functionality
                            })
                        }}
                    >
                        {"[⬇ DOWNLOAD]"}
                    </button>
                </div>
            </div>
        </div>
    }
}