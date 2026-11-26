# Third-Party Notices

GridForge is MIT licensed. It depends on the following Rust crates and embedded fonts.

This inventory was generated from `cargo metadata --locked`. Full license texts and copyright notices are retained in the published crate sources and their upstream repositories.

## Embedded fonts

- **Ubuntu Light** — used by egui and by the headless export text renderer. Licensed under the Ubuntu Font Licence 1.0 (`UFL.txt` in `epaint_default_fonts`).
- **Hack Regular** — used for exported pin numbers and monospaced readouts. Licensed under the Hack/MIT-style license (`Hack-Regular.txt` in `epaint_default_fonts`).
- **Noto Emoji / egui icon fonts** — bundled by egui for UI glyphs; see `epaint_default_fonts` for their licenses.

## Rust dependencies by declared license

### (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0

- `epaint_default_fonts 0.37.0` — https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts

### (MIT OR Apache-2.0) AND Unicode-3.0

- `unicode-ident 1.0.27` — https://github.com/dtolnay/unicode-ident
- `unicode-properties 0.1.5` — https://github.com/unicode-rs/unicode-properties

### 0BSD OR MIT OR Apache-2.0

- `adler2 2.0.1` — https://github.com/oyvindln/adler2

### Apache-2.0

- `ab_glyph 0.2.32` — https://github.com/alexheretic/ab-glyph
- `ab_glyph_rasterizer 0.1.10` — https://github.com/alexheretic/ab-glyph
- `accesskit_winit 0.34.2` — https://github.com/AccessKit/accesskit
- `codespan-reporting 0.13.1` — https://github.com/brendanzab/codespan
- `gethostname 1.1.0` — https://codeberg.org/swsnr/gethostname.rs.git
- `gl_generator 0.14.0` — https://github.com/brendanzab/gl-rs/
- `glutin 0.32.3` — https://github.com/rust-windowing/glutin
- `glutin_egl_sys 0.7.1` — https://github.com/rust-windowing/glutin
- `glutin_glx_sys 0.6.1` — https://github.com/rust-windowing/glutin
- `glutin_wgl_sys 0.6.1` — https://github.com/rust-windowing/glutin
- `khronos_api 3.1.0` — https://github.com/brendanzab/gl-rs/
- `owned_ttf_parser 0.25.1` — https://github.com/alexheretic/owned-ttf-parser
- `unicode-general-category 1.1.0` — https://github.com/yeslogic/unicode-general-category
- `winit 0.30.13` — https://github.com/rust-windowing/winit

### Apache-2.0 AND MIT

- `dpi 0.1.2` — https://github.com/rust-windowing/winit

### Apache-2.0 OR GPL-2.0-only

- `self_cell 1.3.0` — https://github.com/Voultapher/self_cell

### Apache-2.0 OR MIT

- `async-channel 2.5.0` — https://github.com/smol-rs/async-channel
- `async-executor 1.14.1` — https://github.com/smol-rs/async-executor
- `async-io 2.6.0` — https://github.com/smol-rs/async-io
- `async-lock 3.5.0` — https://github.com/smol-rs/async-lock
- `async-process 2.5.0` — https://github.com/smol-rs/async-process
- `async-signal 0.2.14` — https://github.com/smol-rs/async-signal
- `async-task 4.7.1` — https://github.com/smol-rs/async-task
- `atomic-waker 1.1.2` — https://github.com/smol-rs/atomic-waker
- `atspi 0.29.0` — https://github.com/odilia-app/atspi
- `atspi-common 0.13.0` — https://github.com/odilia-app/atspi
- `atspi-proxies 0.13.0` — https://github.com/odilia-app/atspi
- `autocfg 1.5.1` — https://github.com/cuviper/autocfg
- `bit-set 0.10.0` — https://github.com/contain-rs/bit-set
- `bit-vec 0.9.1` — https://github.com/contain-rs/bit-vec
- `blocking 1.7.0` — https://github.com/smol-rs/blocking
- `color 0.3.3` — https://github.com/linebender/color
- `concurrent-queue 2.5.0` — https://github.com/smol-rs/concurrent-queue
- `equivalent 1.0.3` — https://github.com/indexmap-rs/equivalent
- `event-listener 5.4.2` — https://github.com/smol-rs/event-listener
- `event-listener-strategy 0.5.4` — https://github.com/smol-rs/event-listener-strategy
- `fastrand 2.5.0` — https://github.com/smol-rs/fastrand
- `fearless_simd 0.4.1` — https://github.com/linebender/fearless_simd
- `futures-lite 2.6.1` — https://github.com/smol-rs/futures-lite
- `glifo 0.3.0` — https://github.com/linebender/vello
- `idna_adapter 1.2.2` — https://github.com/hsivonen/idna_adapter
- `indexmap 2.14.2` — https://github.com/indexmap-rs/indexmap
- `kurbo 0.13.1` — https://github.com/linebender/kurbo
- `linebender_resource_handle 0.1.1` — https://github.com/linebender/raw_resource_handle
- `nohash-hasher 0.2.0` — https://github.com/paritytech/nohash-hasher
- `parking 2.2.1` — https://github.com/smol-rs/parking
- `peniko 0.6.1` — https://github.com/linebender/peniko
- `pin-project 1.2.0` — https://github.com/taiki-e/pin-project
- `pin-project-internal 1.2.0` — https://github.com/taiki-e/pin-project
- `pin-project-lite 0.2.18` — https://github.com/taiki-e/pin-project-lite
- `polling 3.11.0` — https://github.com/smol-rs/polling
- `portable-atomic 1.15.0` — https://github.com/taiki-e/portable-atomic
- `portable-atomic-util 0.2.8` — https://github.com/taiki-e/portable-atomic-util
- `rustc-hash 2.1.3` — https://github.com/rust-lang/rustc-hash
- `simd_cesu8 1.2.0` — https://github.com/seancroach/simd_cesu8
- `utf8_iter 1.1.0` — https://github.com/hsivonen/utf8_iter
- `utf_types 1.0.0` — https://github.com/hsivonen/utf_types
- `uuid 1.29.3` — https://github.com/uuid-rs/uuid
- `vello_common 0.2.0` — https://github.com/linebender/vello
- `vello_cpu 0.2.0` — https://github.com/linebender/vello

### Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT

- `linux-raw-sys 0.12.1` — https://github.com/sunfishcode/linux-raw-sys
- `linux-raw-sys 0.4.15` — https://github.com/sunfishcode/linux-raw-sys
- `rustix 0.38.44` — https://github.com/bytecodealliance/rustix
- `rustix 1.1.6` — https://github.com/bytecodealliance/rustix
- `wasip2 1.0.4+wasi-0.2.12` — https://github.com/bytecodealliance/wasi-rs
- `wit-bindgen 0.57.1` — https://github.com/bytecodealliance/wit-bindgen

### Apache-2.0/MIT

- `rustc-hash 1.1.0` — https://github.com/rust-lang-nursery/rustc-hash

### BSD-2-Clause OR Apache-2.0 OR MIT

- `zerocopy 0.8.64` — https://github.com/google/zerocopy
- `zerocopy-derive 0.8.64` — https://github.com/google/zerocopy

### BSD-3-Clause

- `alloc-no-stdlib 2.0.4` — https://github.com/dropbox/rust-alloc-no-stdlib
- `alloc-stdlib 0.2.4` — https://github.com/dropbox/rust-alloc-no-stdlib

### BSD-3-Clause OR Apache-2.0

- `moxcms 0.8.1` — https://github.com/awxkee/moxcms.git
- `pxfm 0.1.30` — https://github.com/awxkee/pxfm

### BSD-3-Clause OR MIT OR Apache-2.0

- `num_enum 0.7.6` — https://github.com/illicitonion/num_enum
- `num_enum_derive 0.7.6` — https://github.com/illicitonion/num_enum

### BSD-3-Clause/MIT

- `brotli-decompressor 5.0.3` — https://github.com/dropbox/rust-brotli-decompressor

### BSL-1.0

- `clipboard-win 5.4.3` — https://github.com/DoumanAsh/clipboard-win
- `error-code 3.4.0` — https://github.com/DoumanAsh/error-code

### ISC

- `libloading 0.8.9` — https://github.com/nagisa/rust_libloading/

### MIT

- `android-properties 0.2.2` — https://github.com/miklelappo/android-properties
- `block2 0.5.1` — https://github.com/madsmtm/objc2
- `block2 0.6.2` — https://github.com/madsmtm/objc2
- `bytes 1.12.2` — https://github.com/tokio-rs/bytes
- `calloop 0.13.0` — https://github.com/Smithay/calloop
- `calloop 0.14.5` — https://github.com/Smithay/calloop
- `calloop-wayland-source 0.3.0` — https://github.com/smithay/calloop-wayland-source
- `calloop-wayland-source 0.4.1` — https://github.com/smithay/calloop-wayland-source
- `cfg_aliases 0.2.2` — https://github.com/katharostech/cfg_aliases
- `combine 4.6.9` — https://github.com/Marwes/combine
- `crunchy 0.2.4` — https://github.com/eira-fransham/crunchy
- `dispatch 0.2.0` — http://github.com/SSheldon/rust-dispatch
- `dlib 0.5.3` — https://github.com/elinorbgr/dlib
- `embed-resource 3.0.12` — https://github.com/nabijaczleweli/rust-embed-resource
- `endi 1.1.1` — https://github.com/zeenix/endi
- `fax 0.2.7` — https://github.com/pdf-rs/fax
- `glutin-winit 0.5.0` — https://github.com/rust-windowing/glutin
- `harfrust 0.12.0` — https://github.com/harfbuzz/harfrust
- `libm 0.2.16` — https://github.com/rust-lang/compiler-builtins
- `libredox 0.1.25` — https://gitlab.redox-os.org/redox-os/libredox.git
- `memoffset 0.9.1` — https://github.com/Gilnaa/memoffset
- `nom 8.0.0` — https://github.com/rust-bakery/nom
- `objc-sys 0.3.5` — https://github.com/madsmtm/objc2
- `objc2 0.5.3` — https://github.com/madsmtm/objc2
- `objc2 0.6.5` — https://github.com/madsmtm/objc2
- `objc2-app-kit 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-cloud-kit 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-contacts 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-core-data 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-core-image 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-core-location 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-encode 4.1.0` — https://github.com/madsmtm/objc2
- `objc2-foundation 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-foundation 0.3.2` — https://github.com/madsmtm/objc2
- `objc2-link-presentation 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-metal 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-quartz-core 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-symbols 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-ui-kit 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-uniform-type-identifiers 0.2.2` — https://github.com/madsmtm/objc2
- `objc2-user-notifications 0.2.2` — https://github.com/madsmtm/objc2
- `orbclient 0.3.55` — https://gitlab.redox-os.org/redox-os/orbclient
- `os_pipe 1.2.3` — https://github.com/oconnor663/os_pipe.rs
- `phf 0.14.0` — https://github.com/rust-phf/rust-phf
- `phf_generator 0.14.0` — https://github.com/rust-phf/rust-phf
- `phf_macros 0.14.0` — https://github.com/rust-phf/rust-phf
- `phf_shared 0.14.0` — https://github.com/rust-phf/rust-phf
- `quick-xml 0.41.0` — https://github.com/tafia/quick-xml
- `redox_syscall 0.4.1` — https://gitlab.redox-os.org/redox-os/syscall
- `redox_syscall 0.5.18` — https://gitlab.redox-os.org/redox-os/syscall
- `redox_syscall 0.9.5` — https://gitlab.redox-os.org/redox-os/kernel
- `rfd 0.18.0` — https://github.com/PolyMeilex/rfd
- `simd-adler32 0.3.10` — https://github.com/mcountryman/simd-adler32
- `slab 0.4.12` — https://github.com/tokio-rs/slab
- `smithay-client-toolkit 0.19.2` — https://github.com/smithay/client-toolkit
- `smithay-client-toolkit 0.20.0` — https://github.com/smithay/client-toolkit
- `smithay-clipboard 0.7.3` — https://github.com/smithay/smithay-clipboard
- `synstructure 0.14.0` — https://github.com/mystor/synstructure
- `tiff 0.11.3` — https://github.com/image-rs/image-tiff
- `tokio 1.54.1` — https://github.com/tokio-rs/tokio
- `tracing 0.1.44` — https://github.com/tokio-rs/tracing
- `tracing-attributes 0.1.31` — https://github.com/tokio-rs/tracing
- `tracing-core 0.1.36` — https://github.com/tokio-rs/tracing
- `tree_magic_mini 3.2.2` — https://github.com/mbrubeck/tree_magic/
- `uds_windows 1.2.1` — https://github.com/haraldh/rust_uds_windows
- `vswhom 0.1.0` — https://github.com/nabijaczleweli/vswhom.rs
- `vswhom-sys 0.1.3` — https://github.com/nabijaczleweli/vswhom-sys.rs
- `wayland-backend 0.3.17` — https://github.com/smithay/wayland-rs
- `wayland-client 0.31.15` — https://github.com/smithay/wayland-rs
- `wayland-csd-frame 0.3.0` — https://github.com/rust-windowing/wayland-csd-frame
- `wayland-cursor 0.31.14` — https://github.com/smithay/wayland-rs
- `wayland-protocols 0.32.13` — https://github.com/smithay/wayland-rs
- `wayland-protocols-experimental 20250721.0.1` — https://github.com/smithay/wayland-rs
- `wayland-protocols-misc 0.3.12` — https://github.com/smithay/wayland-rs
- `wayland-protocols-plasma 0.3.12` — https://github.com/smithay/wayland-rs
- `wayland-protocols-wlr 0.3.12` — https://github.com/smithay/wayland-rs
- `wayland-scanner 0.31.11` — https://github.com/smithay/wayland-rs
- `wayland-sys 0.31.11` — https://github.com/smithay/wayland-rs
- `winnow 1.0.5` — https://github.com/winnow-rs/winnow
- `winreg 0.56.0` — https://github.com/gentoo90/winreg-rs
- `x11-dl 2.21.0` — https://github.com/AltF02/x11-rs.git
- `xcursor 0.3.11` — https://github.com/esposm03/xcursor-rs
- `xkbcommon-dl 0.4.2` — https://github.com/rust-windowing/xkbcommon-dl
- `xml-rs 0.8.29` — https://github.com/kornelski/xml-rs
- `zbus 5.19.0` — https://github.com/z-galaxy/zbus/
- `zbus-lockstep 0.5.2` — https://github.com/luukvanderduim/zbus-lockstep
- `zbus-lockstep-macros 0.5.2` — https://github.com/luukvanderduim/zbus-lockstep
- `zbus_macros 5.19.0` — https://github.com/z-galaxy/zbus/
- `zbus_names 4.3.5` — https://github.com/z-galaxy/zbus/
- `zbus_xml 5.2.1` — https://github.com/z-galaxy/zbus/
- `zcheapstr 1.4.0` — https://github.com/z-galaxy/zcheapstr/
- `zmij 1.0.23` — https://github.com/dtolnay/zmij
- `zvariant 5.15.1` — https://github.com/z-galaxy/zbus/
- `zvariant_derive 5.15.1` — https://github.com/z-galaxy/zbus/
- `zvariant_utils 4.2.0` — https://github.com/z-galaxy/zbus/

### MIT / Apache-2.0

- `cgl 0.3.2` — https://github.com/servo/cgl-rs

### MIT OR Apache-2.0

- `accesskit 0.25.2` — https://github.com/AccessKit/accesskit
- `accesskit_atspi_common 0.21.1` — https://github.com/AccessKit/accesskit
- `accesskit_consumer 0.39.2` — https://github.com/AccessKit/accesskit
- `accesskit_ios 0.2.2` — https://github.com/AccessKit/accesskit
- `accesskit_macos 0.27.2` — https://github.com/AccessKit/accesskit
- `accesskit_unix 0.24.1` — https://github.com/AccessKit/accesskit
- `accesskit_windows 0.35.2` — https://github.com/AccessKit/accesskit
- `ahash 0.8.12` — https://github.com/tkaitchuck/ahash
- `android-activity 0.6.1` — https://github.com/rust-mobile/android-activity
- `arboard 3.7.0` — https://github.com/1Password/arboard
- `arrayvec 0.7.8` — https://github.com/bluss/arrayvec
- `as-raw-xcb-connection 1.0.1` — https://github.com/psychon/as-raw-xcb-connection
- `async-broadcast 0.7.2` — https://github.com/smol-rs/async-broadcast
- `async-recursion 1.2.0` — https://github.com/dcchut/async-recursion
- `async-trait 0.1.92` — https://github.com/dtolnay/async-trait
- `base64 0.22.1` — https://github.com/marshallpierce/rust-base64
- `bitflags 2.13.2` — https://github.com/bitflags/bitflags
- `bumpalo 3.20.4` — https://github.com/fitzgen/bumpalo
- `cc 1.11.3` — https://github.com/rust-lang/cc-rs
- `cfg-if 1.0.5` — https://github.com/rust-lang/cfg-if
- `core-foundation 0.9.4` — https://github.com/servo/core-foundation-rs
- `core-foundation-sys 0.8.7` — https://github.com/servo/core-foundation-rs
- `core-graphics 0.23.2` — https://github.com/servo/core-foundation-rs
- `core-graphics-types 0.1.3` — https://github.com/servo/core-foundation-rs
- `crc32fast 1.5.5` — https://github.com/srijs/rust-crc32fast
- `crossbeam-deque 0.8.8` — https://github.com/crossbeam-rs/crossbeam
- `crossbeam-epoch 0.9.21` — https://github.com/crossbeam-rs/crossbeam
- `crossbeam-utils 0.8.23` — https://github.com/crossbeam-rs/crossbeam
- `displaydoc 0.2.7` — https://github.com/yaahc/displaydoc
- `document-features 0.2.12` — https://github.com/slint-ui/document-features
- `ecolor 0.37.0` — https://github.com/emilk/egui
- `eframe 0.37.0` — https://github.com/emilk/egui/tree/main/crates/eframe
- `egui 0.37.0` — https://github.com/emilk/egui
- `egui-wgpu 0.37.0` — https://github.com/emilk/egui/tree/main/crates/egui-wgpu
- `egui-winit 0.37.0` — https://github.com/emilk/egui/tree/main/crates/egui-winit
- `egui_glow 0.37.0` — https://github.com/emilk/egui/tree/main/crates/egui_glow
- `either 1.19.0` — https://github.com/rayon-rs/either
- `emath 0.37.0` — https://github.com/emilk/egui/tree/main/crates/emath
- `enumflags2 0.7.12` — https://github.com/meithecatte/enumflags2
- `enumflags2_derive 0.7.12` — https://github.com/meithecatte/enumflags2
- `epaint 0.37.0` — https://github.com/emilk/egui/tree/main/crates/epaint
- `errno 0.3.15` — https://github.com/lambda-fairy/rust-errno
- `euclid 0.22.14` — https://github.com/servo/euclid
- `fdeflate 0.3.7` — https://github.com/image-rs/fdeflate
- `find-msvc-tools 0.1.15` — https://github.com/rust-lang/cc-rs
- `fixedbitset 0.5.9` — https://github.com/petgraph/fixedbitset
- `flate2 1.1.11` — https://github.com/rust-lang/flate2-rs
- `font-types 0.12.7` — https://github.com/googlefonts/fontations
- `form_urlencoded 1.2.3` — https://github.com/servo/rust-url
- `futures-core 0.3.34` — https://github.com/rust-lang/futures-rs
- `futures-io 0.3.34` — https://github.com/rust-lang/futures-rs
- `futures-macro 0.3.34` — https://github.com/rust-lang/futures-rs
- `futures-task 0.3.34` — https://github.com/rust-lang/futures-rs
- `futures-util 0.3.34` — https://github.com/rust-lang/futures-rs
- `getrandom 0.3.4` — https://github.com/rust-random/getrandom
- `getrandom 0.4.3` — https://github.com/rust-random/getrandom
- `half 2.7.1` — https://github.com/VoidStarKat/half-rs
- `hashbrown 0.15.5` — https://github.com/rust-lang/hashbrown
- `hashbrown 0.17.2` — https://github.com/rust-lang/hashbrown
- `hermit-abi 0.5.3` — https://github.com/hermit-os/hermit-rs
- `hex 0.4.3` — https://github.com/KokaKiwi/rust-hex
- `idna 1.1.0` — https://github.com/servo/rust-url/
- `image 0.25.10` — https://github.com/image-rs/image
- `image-webp 0.2.4` — https://github.com/image-rs/image-webp
- `itertools 0.15.0` — https://github.com/rust-itertools/itertools
- `itoa 1.0.19` — https://github.com/dtolnay/itoa
- `jni 0.22.4` — https://github.com/jni-rs/jni-rs
- `jni-macros 0.22.4` — https://github.com/jni-rs/jni-rs
- `jni-sys 0.3.1` — https://github.com/jni-rs/jni-sys
- `jni-sys 0.4.1` — https://github.com/jni-rs/jni-sys
- `jni-sys-macros 0.4.1` — https://github.com/jni-rs/jni-sys
- `jobserver 0.1.35` — https://github.com/rust-lang/jobserver-rs
- `js-sys 0.3.107` — https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys
- `jxl-bitstream 1.1.0` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-coding 1.0.1` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-color 0.11.0` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-frame 0.13.3` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-grid 0.6.2` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-image 0.13.0` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-jbr 0.2.1` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-modular 0.11.3` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-oxide 0.12.6` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-oxide-common 1.0.0` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-render 0.12.4` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-threadpool 1.0.0` — https://github.com/tirr-c/jxl-oxide.git
- `jxl-vardct 0.11.1` — https://github.com/tirr-c/jxl-oxide.git
- `libc 0.2.191` — https://github.com/rust-lang/libc
- `litrs 1.0.1` — https://github.com/LukasKalbertodt/litrs
- `lock_api 0.4.14` — https://github.com/Amanieu/parking_lot
- `log 0.4.35` — https://github.com/rust-lang/log
- `memmap2 0.9.12` — https://github.com/RazrFalcon/memmap2-rs
- `naga 30.0.2` — https://github.com/gfx-rs/wgpu
- `naga-types 30.0.2` — https://github.com/gfx-rs/wgpu
- `ndk 0.9.0` — https://github.com/rust-mobile/ndk
- `ndk-context 0.1.1` — https://github.com/rust-windowing/android-ndk-rs
- `ndk-sys 0.6.0+11769913` — https://github.com/rust-mobile/ndk
- `num-traits 0.2.19` — https://github.com/rust-num/num-traits
- `once_cell 1.21.4` — https://github.com/matklad/once_cell
- `ordered-stream 0.2.0` — https://github.com/danieldg/ordered-stream
- `parking_lot 0.12.5` — https://github.com/Amanieu/parking_lot
- `parking_lot_core 0.9.12` — https://github.com/Amanieu/parking_lot
- `percent-encoding 2.3.2` — https://github.com/servo/rust-url/
- `petgraph 0.8.3` — https://github.com/petgraph/petgraph
- `piper 0.2.5` — https://github.com/smol-rs/piper
- `pkg-config 0.3.34` — https://github.com/rust-lang/pkg-config-rs
- `png 0.18.1` — https://github.com/image-rs/image-png
- `pollster 1.0.3` — https://github.com/zesterer/pollster
- `polycool 0.4.0` — https://github.com/linebender/kurbo
- `proc-macro-crate 3.5.0` — https://github.com/bkchr/proc-macro-crate
- `proc-macro2 1.0.107` — https://github.com/dtolnay/proc-macro2
- `profiling 1.0.18` — https://github.com/aclysma/profiling
- `quote 1.0.47` — https://github.com/dtolnay/quote
- `rayon 1.12.0` — https://github.com/rayon-rs/rayon
- `rayon-core 1.13.0` — https://github.com/rayon-rs/rayon
- `read-fonts 0.41.0` — https://github.com/googlefonts/fontations
- `renderdoc-sys 1.1.0` — https://github.com/ebkalderon/renderdoc-rs
- `rustc_version 0.4.1` — https://github.com/djc/rustc-version-rs
- `rustversion 1.0.23` — https://github.com/dtolnay/rustversion
- `scopeguard 1.2.0` — https://github.com/bluss/scopeguard
- `semver 1.0.28` — https://github.com/dtolnay/semver
- `serde 1.0.229` — https://github.com/serde-rs/serde
- `serde_core 1.0.229` — https://github.com/serde-rs/serde
- `serde_derive 1.0.229` — https://github.com/serde-rs/serde
- `serde_json 1.0.154` — https://github.com/serde-rs/json
- `serde_repr 0.1.21` — https://github.com/dtolnay/serde-repr
- `serde_spanned 1.1.3` — https://github.com/toml-rs/toml
- `shlex 2.0.1` — https://github.com/comex/rust-shlex
- `signal-hook-registry 1.4.8` — https://github.com/vorner/signal-hook
- `simdutf8 0.1.5` — https://github.com/rusticstuff/simdutf8
- `siphasher 1.0.4` — https://github.com/jedisct1/rust-siphash
- `skrifa 0.44.0` — https://github.com/googlefonts/fontations
- `smallvec 1.16.6` — https://github.com/smallvec/smallvec
- `smol_str 0.2.2` — https://github.com/rust-analyzer/smol_str
- `stable_deref_trait 1.2.1` — https://github.com/storyyeller/stable_deref_trait
- `static_assertions 1.1.0` — https://github.com/nvzqz/static-assertions-rs
- `syn 2.0.119` — https://github.com/dtolnay/syn
- `syn 3.0.10` — https://github.com/dtolnay/syn
- `tempfile 3.27.0` — https://github.com/Stebalien/tempfile
- `thiserror 1.0.69` — https://github.com/dtolnay/thiserror
- `thiserror 2.0.21` — https://github.com/dtolnay/thiserror
- `thiserror-impl 1.0.69` — https://github.com/dtolnay/thiserror
- `thiserror-impl 2.0.21` — https://github.com/dtolnay/thiserror
- `toml 1.2.2+spec-1.1.0` — https://github.com/toml-rs/toml
- `toml_datetime 1.1.3+spec-1.1.0` — https://github.com/toml-rs/toml
- `toml_edit 0.25.20+spec-1.1.0` — https://github.com/toml-rs/toml
- `toml_parser 1.1.6+spec-1.1.0` — https://github.com/toml-rs/toml
- `toml_writer 1.2.0+spec-1.1.0` — https://github.com/toml-rs/toml
- `ttf-parser 0.25.1` — https://github.com/harfbuzz/ttf-parser
- `unicode-segmentation 1.13.3` — https://github.com/unicode-rs/unicode-segmentation
- `unicode-width 0.2.3` — https://github.com/unicode-rs/unicode-width
- `url 2.5.9` — https://github.com/servo/rust-url
- `wasm-bindgen 0.2.130` — https://github.com/wasm-bindgen/wasm-bindgen
- `wasm-bindgen-futures 0.4.80` — https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures
- `wasm-bindgen-macro 0.2.130` — https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro
- `wasm-bindgen-macro-support 0.2.130` — https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support
- `wasm-bindgen-shared 0.2.130` — https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared
- `web-sys 0.3.107` — https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys
- `web-time 1.1.0` — https://github.com/daxpedda/web-time
- `webbrowser 1.2.7` — https://github.com/amodm/webbrowser-rs
- `weezl 0.1.12` — https://github.com/image-rs/weezl
- `wgpu 30.0.2` — https://github.com/gfx-rs/wgpu
- `wgpu-core 30.0.2` — https://github.com/gfx-rs/wgpu
- `wgpu-core-deps-windows-linux-android 30.0.2` — https://github.com/gfx-rs/wgpu
- `wgpu-hal 30.0.2` — https://github.com/gfx-rs/wgpu
- `wgpu-naga-bridge 30.0.2` — https://github.com/gfx-rs/wgpu
- `wgpu-types 30.0.2` — https://github.com/gfx-rs/wgpu
- `windows 0.62.2` — https://github.com/microsoft/windows-rs
- `windows-collections 0.3.2` — https://github.com/microsoft/windows-rs
- `windows-core 0.62.2` — https://github.com/microsoft/windows-rs
- `windows-future 0.3.2` — https://github.com/microsoft/windows-rs
- `windows-implement 0.60.2` — https://github.com/microsoft/windows-rs
- `windows-interface 0.59.3` — https://github.com/microsoft/windows-rs
- `windows-link 0.2.1` — https://github.com/microsoft/windows-rs
- `windows-numerics 0.3.1` — https://github.com/microsoft/windows-rs
- `windows-result 0.4.1` — https://github.com/microsoft/windows-rs
- `windows-strings 0.5.1` — https://github.com/microsoft/windows-rs
- `windows-sys 0.52.0` — https://github.com/microsoft/windows-rs
- `windows-sys 0.59.0` — https://github.com/microsoft/windows-rs
- `windows-sys 0.61.2` — https://github.com/microsoft/windows-rs
- `windows-targets 0.52.6` — https://github.com/microsoft/windows-rs
- `windows-threading 0.2.1` — https://github.com/microsoft/windows-rs
- `windows_aarch64_gnullvm 0.52.6` — https://github.com/microsoft/windows-rs
- `windows_aarch64_msvc 0.52.6` — https://github.com/microsoft/windows-rs
- `windows_i686_gnu 0.52.6` — https://github.com/microsoft/windows-rs
- `windows_i686_gnullvm 0.52.6` — https://github.com/microsoft/windows-rs
- `windows_i686_msvc 0.52.6` — https://github.com/microsoft/windows-rs
- `windows_x86_64_gnu 0.52.6` — https://github.com/microsoft/windows-rs
- `windows_x86_64_gnullvm 0.52.6` — https://github.com/microsoft/windows-rs
- `windows_x86_64_msvc 0.52.6` — https://github.com/microsoft/windows-rs
- `wl-clipboard-rs 0.9.5` — https://github.com/YaLTeR/wl-clipboard-rs
- `x11rb 0.13.2` — https://github.com/psychon/x11rb
- `x11rb-protocol 0.13.2` — https://github.com/psychon/x11rb

### MIT OR Apache-2.0 OR LGPL-2.1-or-later

- `r-efi 5.3.0` — https://github.com/r-efi/r-efi
- `r-efi 6.0.0` — https://github.com/r-efi/r-efi

### MIT OR Apache-2.0 OR Zlib

- `cursor-icon 1.2.0` — https://github.com/rust-windowing/cursor-icon
- `glow 0.17.0` — https://github.com/grovesNL/glow
- `raw-window-handle 0.6.2` — https://github.com/rust-windowing/raw-window-handle
- `xkeysym 0.2.1` — https://github.com/notgull/xkeysym
- `zune-core 0.5.3` — https://github.com/etemesi254/zune-image
- `zune-jpeg 0.5.15` — https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg

### MIT OR Zlib OR Apache-2.0

- `miniz_oxide 0.8.9` — https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide
- `miniz_oxide 0.9.1` — https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide

### MIT/Apache-2.0

- `bitflags 1.3.2` — https://github.com/bitflags/bitflags
- `downcast-rs 1.2.1` — https://github.com/marcianx/downcast-rs
- `foreign-types 0.5.0` — https://github.com/sfackler/foreign-types
- `foreign-types-macros 0.2.4` — https://github.com/sfackler/foreign-types
- `foreign-types-shared 0.3.1` — https://github.com/sfackler/foreign-types
- `guillotiere 0.7.0` — https://github.com/nical/guillotiere
- `plain 0.2.3` — https://github.com/randomites/plain
- `quick-error 2.0.1` — http://github.com/tailhook/quick-error
- `scoped-tls 1.0.1` — https://github.com/alexcrichton/scoped-tls
- `send_wrapper 0.6.0` — https://github.com/thk1/send_wrapper
- `type-map 0.5.1` — https://github.com/kardeiz/type-map
- `version_check 0.9.5` — https://github.com/SergioBenitez/version_check

### Unicode-3.0

- `icu_collections 2.4.0` — https://github.com/unicode-org/icu4x
- `icu_locale_core 2.4.0` — https://github.com/unicode-org/icu4x
- `icu_normalizer 2.4.0` — https://github.com/unicode-org/icu4x
- `icu_normalizer_data 2.4.0` — https://github.com/unicode-org/icu4x
- `icu_properties 2.4.0` — https://github.com/unicode-org/icu4x
- `icu_properties_data 2.4.0` — https://github.com/unicode-org/icu4x
- `icu_provider 2.4.0` — https://github.com/unicode-org/icu4x
- `litemap 0.8.3` — https://github.com/unicode-org/icu4x
- `potential_utf 0.1.6` — https://github.com/unicode-org/icu4x
- `tinystr 0.8.5` — https://github.com/unicode-org/icu4x
- `writeable 0.6.4` — https://github.com/unicode-org/icu4x
- `yoke 0.8.4` — https://github.com/unicode-org/icu4x
- `yoke-derive 0.8.4` — https://github.com/unicode-org/icu4x
- `zerofrom 0.1.8` — https://github.com/unicode-org/icu4x
- `zerofrom-derive 0.1.8` — https://github.com/unicode-org/icu4x
- `zerotrie 0.2.5` — https://github.com/unicode-org/icu4x
- `zerovec 0.11.9` — https://github.com/unicode-org/icu4x
- `zerovec-derive 0.11.7` — https://github.com/unicode-org/icu4x

### Unlicense OR MIT

- `byteorder-lite 0.1.0` — https://github.com/image-rs/byteorder-lite
- `memchr 2.8.3` — https://github.com/BurntSushi/memchr
- `winapi-util 0.1.11` — https://github.com/BurntSushi/winapi-util

### Unlicense/MIT

- `same-file 1.0.6` — https://github.com/BurntSushi/same-file
- `walkdir 2.5.1` — https://github.com/BurntSushi/walkdir

### Zlib

- `foldhash 0.1.5` — https://github.com/orlp/foldhash
- `foldhash 0.2.0` — https://github.com/orlp/foldhash
- `slotmap 1.1.1` — https://github.com/orlp/slotmap
- `zlib-rs 0.6.8` — https://github.com/trifectatechfoundation/zlib-rs

### Zlib OR Apache-2.0 OR MIT

- `bytemuck 1.25.2` — https://github.com/Lokathor/bytemuck
- `bytemuck_derive 1.12.1` — https://github.com/Lokathor/bytemuck
- `dispatch2 0.3.1` — https://github.com/madsmtm/objc2
- `objc2-app-kit 0.3.2` — https://github.com/madsmtm/objc2
- `objc2-core-foundation 0.3.2` — https://github.com/madsmtm/objc2
- `objc2-core-graphics 0.3.2` — https://github.com/madsmtm/objc2
- `objc2-io-surface 0.3.2` — https://github.com/madsmtm/objc2
- `objc2-ui-kit 0.3.2` — https://github.com/madsmtm/objc2
- `objc2-uniform-type-identifiers 0.3.2` — https://github.com/madsmtm/objc2

## Direct dependencies

- `eframe` / `egui` / `epaint` / `epaint_default_fonts` — MIT OR Apache-2.0
- `image` — MIT OR Apache-2.0
- `jxl-oxide` / `jxl-*` — MIT OR Apache-2.0 (pure Rust JPEG XL decoder)
- `moxcms` — Apache-2.0 OR MIT (pure Rust ICC color management)
- `png` — MIT OR Apache-2.0
- `rfd` — MIT OR Apache-2.0
- `serde` / `serde_json` — MIT OR Apache-2.0
- `ab_glyph` — MIT OR Apache-2.0
- `base64` — MIT OR Apache-2.0
- `embed-resource` (build only) — MIT

If you redistribute a binary built from this source tree, keep this file and `LICENSE` alongside the executable.
