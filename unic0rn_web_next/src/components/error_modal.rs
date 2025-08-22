use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct ErrorModalProps {
    pub error: Option<String>,
    pub on_dismiss: Callback<()>,
}

#[function_component(ErrorModal)]
pub fn error_modal(props: &ErrorModalProps) -> Html {
    if let Some(error) = &props.error {
        html! {
            <div style="position: fixed; inset: 0; background: rgba(0,0,0,0.8); display: flex; align-items: center; justify-content: center; z-index: 1200;">
                <div class="cyber-panel" style="max-width: 500px; padding: 2rem; border: 2px solid var(--error-red);">
                    <div style="display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem;">
                        <span style="color: var(--error-red); font-size: 2rem;">{"⚠"}</span>
                        <h2 style="color: var(--error-red); font-weight: 800;">{"UPLOAD ERROR"}</h2>
                    </div>
                    <p style="color: var(--text-primary); margin-bottom: 1.5rem;">
                        {error}
                    </p>
                    <button
                        onclick={props.on_dismiss.reform(|_| ())}
                        class="cyber-btn"
                        style="background: var(--error-red); color: white; padding: 0.5rem 1.5rem; text-align: left; padding-left: 1rem;"
                    >
                        {"[×] DISMISS"}
                    </button>
                </div>
            </div>
        }
    } else {
        html! {}
    }
}