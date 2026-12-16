use std::{collections::HashMap, time::Instant};

use enigo::{Button, Coordinate::Abs, Enigo, Keyboard, Mouse, Settings};

pub struct EnigoInput {
    enigo: Enigo,
    held_keys: HashMap<super::Key, Instant>,
}

impl EnigoInput {
    pub fn new() -> Self {
        Self {
            enigo: Enigo::new(&Settings::default()).unwrap(),
            held_keys: [].into(),
        }
    }
}

impl Default for EnigoInput {
    fn default() -> Self {
        Self {
            enigo: Enigo::new(&Settings::default()).unwrap(),
            held_keys: [].into(),
        }
    }
}

impl super::Input for EnigoInput {
    fn click_mouse(&mut self, button: super::MouseButton, state: super::MouseState) {
        let _ = self.enigo.button(
            match button {
                super::MouseButton::Left => Button::Left,
                super::MouseButton::Right => Button::Right,
            },
            match state {
                super::MouseState::Pressed => enigo::Direction::Press,
                super::MouseState::Released => enigo::Direction::Release,
            },
        );
    }

    fn move_mouse(&mut self, x: i32, y: i32) {
        self.enigo.move_mouse(x, y, Abs).unwrap();
    }

    fn key_event(&mut self, key: super::Key, state: super::KeyState) {
        let now = std::time::Instant::now().into();

        match state {
            super::KeyState::Pressed => self.held_keys.insert(key, now),
            super::KeyState::Released => self.held_keys.remove(&key),
        };

        if let Ok(key) = key.try_into() {
            let _ = self.enigo.key(
                key,
                match state {
                    super::KeyState::Pressed => enigo::Direction::Press,
                    super::KeyState::Released => enigo::Direction::Release,
                },
            );
        }
    }

    fn release_held_keys_for(&mut self, duration: std::time::Duration) {
        self.held_keys.retain(|key, held_at| {
            if held_at.elapsed() >= duration {
                if let Ok(key) = (*key).try_into() {
                    let _ = self.enigo.key(key, enigo::Direction::Release);
                }
                false
            } else {
                true
            }
        });
    }
}
