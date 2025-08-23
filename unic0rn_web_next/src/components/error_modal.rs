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
            <div class="error-modal-overlay">
                <div class="cyber-panel error-modal-content">
                    <div class="error-modal-header">
                        <span class="error-modal-icon">{"⚠"}</span>
                        <h2 class="error-modal-title">{"UPLOAD ERROR"}</h2>
                    </div>
                    <p class="error-modal-message">
                        {error}
                    </p>
                    <button
                        onclick={props.on_dismiss.reform(|_| ())}
                        class="cyber-btn error-modal-close-btn"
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