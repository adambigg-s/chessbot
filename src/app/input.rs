use std::collections;
use std::io;

use crossterm::event;

use crate::app;

#[derive(Debug, Default)]
pub struct Input {
     keys: collections::HashSet<event::KeyEvent>,
}

impl Input {
     pub fn clear(&mut self) {
          self.keys.clear();
     }

     pub fn get_pressed(&self, code: event::KeyCode) -> Option<event::KeyEvent> {
          self.keys.iter().find(|key| key.code == code).copied()
     }

     pub fn get_char_pressed(&self, chr: char) -> bool {
          for &key in self.keys.iter() {
               if key.code == event::KeyCode::Char(chr) {
                    return true;
               }
          }
          false
     }

     pub fn get_char_mod_pressed(&self, chr: char, modif: event::KeyModifiers) -> bool {
          for &key in self.keys.iter() {
               if key.code == event::KeyCode::Char(chr) && key.modifiers.contains(modif) {
                    return true;
               }
          }
          false
     }

     pub fn capture_events(&mut self) -> io::Result<()> {
          self.clear();
          // while event::poll(app::WAIT_TIME)? {
          //      if let event::Event::Key(key) = event::read()? {
          //           self.process(key);
          //      }
          // }
          if let event::Event::Key(key) = event::read()? {
               self.process(key);
          }
          Ok(())
     }

     fn process(&mut self, key: event::KeyEvent) {
          if key.is_press() {
               self.keys.insert(key);
          }
     }
}
