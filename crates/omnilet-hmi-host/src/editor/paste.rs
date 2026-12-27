//! Track H D11: editor selection text and transactional paste entry points.
use crate::editor::{EditOrigin, EditorTransition, InputEditor};
use crate::runtime::DynamicError;
use omnilet_hmi_render::dynamic::DynamicNode;
impl InputEditor {
    pub fn selected_text(&self) -> Option<&str> {
        self.selection().map(|(start, end)| &self.value[start..end])
    }
    pub fn paste_text(
        &mut self,
        tree: &DynamicNode,
        text: &str,
    ) -> Result<EditorTransition, DynamicError> {
        let Some(node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        let Some(input) = node.input.as_ref() else {
            return Err(DynamicError::Input("focused input metadata missing".into()));
        };
        let method = input.input.clone();
        self.insert_at_cursor(&method, text, EditOrigin::Paste)
    }
}
