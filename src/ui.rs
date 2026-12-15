//! Peças da janela que as ações compartilham.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::{ApplicationWindow, Box, Label, Stack};

use crate::editor::Editor;
use crate::state::State;

#[derive(Clone)]
pub struct Ui {
    pub window: ApplicationWindow,
    pub state: Rc<RefCell<State>>,
    pub editor: Editor,
    pub stack: Stack,
    pub title: Label,
    pub browser: Rc<RefCell<Option<Box>>>,
    pub term: Rc<RefCell<Option<Box>>>,
}
