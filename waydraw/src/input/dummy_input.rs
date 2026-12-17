use std::{collections::HashMap, time::Instant};

#[derive(Default)]
pub struct DummyInput {
    held_keys: HashMap<super::Key, Instant>
}

#[allow(dead_code)]
impl DummyInput {
    pub fn new() -> Self {
        Self {
            held_keys: [].into()
        }
    }
}

impl super::Input for DummyInput {
    fn click_mouse(&mut self, button: crate::input::MouseButton, state: crate::input::MouseState) {
        println!(
            "{} click {}",
            match button {
                crate::input::MouseButton::Left => "Left",
                crate::input::MouseButton::Right => "Right",
            },
            match state {
                crate::input::MouseState::Pressed => "Pressed",
                crate::input::MouseState::Released => "Released",
            }
        );
    }

    fn move_mouse(&mut self, x: i32, y: i32) {
        println!("Move to {}, {}", x, y);
    }

    fn key_event(&mut self, key: super::Key, state: super::KeyState) {
        println!("Key {:?} {:?}", key, state);

        match state {
            super::KeyState::Pressed => self.held_keys.insert(key, std::time::Instant::now()),
            super::KeyState::Released => self.held_keys.remove(&key)
        };
    }

    fn release_held_keys_for(&mut self, duration: std::time::Duration) {
        self.held_keys.retain(|key, held_at| {
            if held_at.elapsed() >= duration {
                let key = super::Key::try_from(*key).unwrap();
                println!("Key {:?} {:?}", key, super::KeyState::Released);

                false
            } else {
                true
            }
        });
    }
}
