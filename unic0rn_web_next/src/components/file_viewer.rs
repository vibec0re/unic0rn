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
                class="modal-content cyber-panel file-viewer-modal"
                onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
            >
                <div class="file-viewer-header">
                    <h2 class="file-viewer-title">
                        {format!("📄 {}", &props.filename)}
                    </h2>
                    <button 
                        class="cyber-btn danger file-viewer-close-btn"
                        onclick={Callback::from({
                            let on_close = props.on_close.clone();
                            move |_: MouseEvent| on_close.emit(())
                        })}
                    >
                        {"[×]"}
                    </button>
                </div>
                
                <div class="file-viewer-content">
                    {if lines.len() > 1000 {
                        html! {
                            <div class="file-viewer-error">
                                {format!("⚠ Large file ({} lines) - showing first 1000 lines", lines.len())}
                            </div>
                        }
                    } else {
                        html! {}
                    }}
                    
                    <pre class="file-viewer-code">
                        {lines.iter().take(1000).enumerate().map(|(i, line)| {
                            html! {
                                <div class="file-viewer-line">
                                    <span class="file-viewer-line-number">
                                        {i + 1}
                                    </span>
                                    <span class="file-viewer-line-content">
                                        {line}
                                    </span>
                                </div>
                            }
                        }).collect::<Html>()}
                    </pre>
                </div>
                
                <div class="file-viewer-footer">
                    <span class="file-viewer-info">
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