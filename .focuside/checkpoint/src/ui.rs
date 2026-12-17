//! Peças da janela que as ações compartilham.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::{Box, Button, Label, Stack};

use crate::editor::Editor;
use crate::state::State;

#[derive(Clone)]
pub struct Ui {
    pub state: Rc<RefCell<State>>,
    pub editor: Editor,
    pub stack: Stack,
    pub title: Label,
    pub browser: Rc<RefCell<Option<Box>>>,
    pub recent: Rc<RefCell<Option<Box>>>,
    pub recent_modified: Rc<Cell<bool>>,
    pub markdown_button: Button,
    pub organize_button: Button,
    pub term_shell: Rc<RefCell<Option<Box>>>,
    pub term_task: Rc<RefCell<Option<Box>>>,
}
