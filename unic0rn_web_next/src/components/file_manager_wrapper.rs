use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FileManagerProps {
    pub app_uuid: uuid::Uuid,
}

#[function_component(FileManager)]
pub fn file_manager(props: &FileManagerProps) -> Html {
    html! {
        <div class="file-manager-container">
            <div class="file-manager-header">
                <div class="file-manager-header-row">
                    <div class="file-manager-header-title">{"📁 FILES"}</div>
                </div>
            </div>
            <div class="file-manager-list">
                <div class="file-manager-empty">{"No files yet"}</div>
            </div>
        </div>
    }
}