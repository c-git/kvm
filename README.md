# KVM - Keyboard Video Mouse

[![dependency status](https://deps.rs/repo/github/c-git/egui_windowed_application_template/status.svg)](https://deps.rs/repo/github/c-git/kvm)
[![Rust General](https://github.com/c-git/egui_windowed_application_template/actions/workflows/general.yml/badge.svg)](https://github.com/c-git/egui_windowed_application_template/actions/workflows/general.yml)

## General explanation

This repo is a test area for me to explore working with the keyboard, mouse and screen in rust.
I'm starting with linux as that's my daily driver and will branch out from there.
The first version will need root access as I intend to use [evdev][evdev].

## List of things to test / try

- Keyboard
  - [ ] Type some predefined text
- Video / Screen
  - [ ] Read the current state of the screen
- Mouse
  - [ ] Draw pattern using the mouse in paint
- Other
  - [ ] Copy over the examples from [evdev][evdev]
  - [ ] Modify the examples to interact with the UI more
  - [ ] Provide a convenient way to do async in egui
  - [ ] query the device (using EVIOCG* ioctls) [Kernel Docs](https://www.kernel.org/doc/Documentation/input/event-codes.txt)

### Testing locally

`cargo run --release`

On Linux you need to first run:

`sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev`

On Fedora Rawhide you need to run:

`dnf install clang clang-devel clang-tools-extra libxkbcommon-devel pkg-config openssl-devel libxcb-devel gtk3-devel atk fontconfig-devel`

## License

All code in this repository is dual-licensed under either:

- Apache License, Version 2.0
- MIT license

at your option.
This means you can select the license you prefer!
This dual-licensing approach is the de-facto standard in the Rust ecosystem and there are very good reasons to include both as noted in
this [issue](https://github.com/bevyengine/bevy/issues/2373) on [Bevy](https://bevyengine.org)'s repo.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.

[evdev]: https://docs.rs/evdev/latest/evdev/
