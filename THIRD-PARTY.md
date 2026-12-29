# Third-party software

Cartlift is built with the libraries below. Every one of them has a license that allows this. Where a library offers several licenses, the first one that Cartlift can meet by this notice is used.

This list is for the builds for Windows, Linux and macOS. A check finds a library that is missing. The versions are looked through before each release; those that count are in `Cargo.lock`.

## Used directly

| Library | Version | License | What for |
|---|---|---|---|
| [aes](https://github.com/RustCrypto/block-ciphers) | 0.9.4 | MIT OR Apache-2.0 | Encrypting and decrypting |
| [aws-lc-rs](https://github.com/aws/aws-lc-rs) | 1.20.0 | ISC AND (Apache-2.0 OR ISC) | Checking the signature of updates |
| [gpui-kit](https://github.com/longbridge/gpui-kit) | 1.1.0 | Apache-2.0 | The window |
| [libhac](https://github.com/nsw-rs/libhac) | 0.1.3 | MIT OR Apache-2.0 | Reading keys, tickets, packages, RomFS and cnmt |
| [libc](https://github.com/rust-lang/libc) | 0.2.191 | MIT OR Apache-2.0 | Free space on Linux |
| [lz4_flex](https://github.com/pseitz/lz4_flex) | 0.14.2 | MIT | Unpacking compressed sections |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Unpacking the titles in newer NACP files |
| [nxformat-packer](https://github.com/fab918/nxformat) | 1.0.4 | MIT | Reading and writing NX, checking NUP |
| [rfd](https://github.com/PolyMeilex/rfd) | 0.18.0 | MIT | The dialogs for files and folders |
| [serde](https://github.com/serde-rs/serde) | 1.0.230 | MIT OR Apache-2.0 | The settings file |
| [serde_json](https://github.com/serde-rs/json) | 1.0.157 | MIT OR Apache-2.0 | The settings file and the theme |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | MIT OR Apache-2.0 | Checksums |
| [ureq](https://github.com/algesten/ureq) | 3.6.0 | MIT OR Apache-2.0 | Asking GitHub for updates |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | MIT OR Apache-2.0 | Free space, language and documents folder of Windows |
| [zstd](https://github.com/gyscos/zstd-rs) | 0.14.3 | BSD-3-Clause | Compressing and unpacking |

## Also in the program

- **zstd** (the C library inside `zstd-sys`): BSD-3-Clause, Copyright (c) Meta Platforms, Inc. and affiliates.
- **AWS-LC** (the C library inside `aws-lc-sys`): several licenses, see below.
- **The list of certificate authorities** of Mozilla (inside `webpki-roots`): CDLA-Permissive-2.0, see below.
- **Lucide** (the icons inside `gpui-kit-assets`): ISC, see below.
- **libxkbcommon**, **libxkbcommon-x11** and **libxcb-xkb** (only in the AppImage for Linux): MIT and similar licenses. Their texts are beside this file in the AppImage.
- **AppImage runtime** 20251108 (the beginning of the AppImage, which opens it): MIT. It contains musl, libfuse (LGPL-2.1), squashfuse and other libraries, which `appimage-runtime.txt` lists with their licenses. It is used as it is, and its source with a way to build it is at <https://github.com/AppImage/type2-runtime/tree/20251108>.

## All libraries

| Library | Version | License |
|---|---|---|
| accesskit | 0.24.1 | MIT OR Apache-2.0 |
| accesskit | 0.25.2 | MIT OR Apache-2.0 |
| accesskit_consumer | 0.38.0 | MIT OR Apache-2.0 |
| accesskit_consumer | 0.39.3 | MIT OR Apache-2.0 |
| accesskit_windows | 0.34.0 | MIT OR Apache-2.0 |
| accesskit_windows | 0.35.3 | MIT OR Apache-2.0 |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| aes | 0.9.4 | MIT OR Apache-2.0 |
| aho-corasick | 1.1.5 | Unlicense OR MIT |
| aligned | 0.4.3 | MIT OR Apache-2.0 |
| aligned-vec | 0.6.4 | MIT |
| alloca | 0.4.0 | MIT |
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 |
| anes | 0.1.6 | MIT OR Apache-2.0 |
| annotate-snippets | 0.12.18 | MIT OR Apache-2.0 |
| anstream | 1.0.1 | MIT OR Apache-2.0 |
| anstyle | 1.0.15 | MIT OR Apache-2.0 |
| anstyle-parse | 1.0.1 | MIT OR Apache-2.0 |
| anstyle-query | 1.1.6 | MIT OR Apache-2.0 |
| anstyle-wincon | 3.0.12 | MIT OR Apache-2.0 |
| anyhow | 1.0.105 | MIT OR Apache-2.0 |
| arc-swap | 1.9.5 | MIT OR Apache-2.0 |
| arraydeque | 0.5.1 | MIT OR Apache-2.0 |
| arrayref | 0.3.9 | BSD-2-Clause |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 |
| as-slice | 0.2.1 | MIT OR Apache-2.0 |
| async-channel | 2.5.0 | Apache-2.0 OR MIT |
| async-executor | 1.14.1 | Apache-2.0 OR MIT |
| async-fs | 2.3.0 | Apache-2.0 OR MIT |
| async-io | 2.7.0 | Apache-2.0 OR MIT |
| async-lock | 3.5.0 | Apache-2.0 OR MIT |
| async-net | 2.0.0 | Apache-2.0 OR MIT |
| async-process | 2.6.0 | Apache-2.0 OR MIT |
| async-task | 4.8.0 | Apache-2.0 OR MIT |
| atomic | 0.5.3 | Apache-2.0 OR MIT |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT |
| av-scenechange | 0.14.1 | MIT |
| av1-grain | 0.2.5 | BSD-2-Clause |
| avif-serialize | 0.8.9 | BSD-3-Clause |
| aws-lc-rs | 1.20.0 | ISC AND (Apache-2.0 OR ISC) |
| aws-lc-sys | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) |
| backtrace | 0.3.77 | MIT OR Apache-2.0 |
| base62 | 2.3.0 | MIT |
| base64 | 0.23.1 | MIT OR Apache-2.0 |
| base64ct | 1.8.3 | Apache-2.0 OR MIT |
| bit-set | 0.11.1 | Apache-2.0 OR MIT |
| bit-vec | 0.10.2 | Apache-2.0 OR MIT |
| bit_field | 0.10.4 | MIT OR Apache-2.0 |
| bitflags | 1.3.2 | MIT OR Apache-2.0 |
| bitflags | 2.13.2 | MIT OR Apache-2.0 |
| bitstream-io | 4.10.0 | MIT OR Apache-2.0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 |
| block-padding | 0.4.2 | MIT OR Apache-2.0 |
| blocking | 1.7.0 | Apache-2.0 OR MIT |
| borsh | 1.9.0 | MIT OR Apache-2.0 |
| bstr | 1.14.0 | MIT OR Apache-2.0 |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| byteorder | 1.5.1 | Unlicense OR MIT |
| byteorder-lite | 0.1.0 | Unlicense OR MIT |
| bytes | 1.12.2 | MIT |
| cast | 0.3.0 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 |
| ciborium | 0.2.2 | Apache-2.0 |
| ciborium-io | 0.2.2 | Apache-2.0 |
| ciborium-ll | 0.2.2 | Apache-2.0 |
| cipher | 0.5.3 | MIT OR Apache-2.0 |
| clap | 4.6.10 | MIT OR Apache-2.0 |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 |
| cmov | 0.5.4 | Apache-2.0 OR MIT |
| color_quant | 1.1.0 | MIT |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT |
| const-oid | 0.10.3 | Apache-2.0 OR MIT |
| const-oid | 0.9.6 | Apache-2.0 OR MIT |
| core_detect | 1.0.0 | MIT OR Apache-2.0 |
| core_maths | 0.1.1 | MIT |
| cpubits | 0.1.1 | MIT OR Apache-2.0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| criterion | 0.8.2 | Apache-2.0 OR MIT |
| criterion-plot | 0.8.2 | Apache-2.0 OR MIT |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 |
| crossbeam-queue | 0.3.14 | MIT OR Apache-2.0 |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| ctutils | 0.4.9 | Apache-2.0 OR MIT |
| data-url | 0.3.2 | MIT OR Apache-2.0 |
| der | 0.7.10 | Apache-2.0 OR MIT |
| derive_more | 2.1.1 | MIT |
| digest | 0.10.7 | MIT OR Apache-2.0 |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 |
| either | 1.19.0 | MIT OR Apache-2.0 |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| encoding_rs_io | 0.1.8 | MIT OR Apache-2.0 |
| enum-iterator | 2.3.0 | 0BSD |
| env_filter | 2.1.0 | MIT OR Apache-2.0 |
| env_logger | 0.11.13 | MIT OR Apache-2.0 |
| equator | 0.4.2 | MIT |
| equivalent | 1.0.3 | Apache-2.0 OR MIT |
| errno | 0.3.15 | MIT OR Apache-2.0 |
| etagere | 0.2.15 | MIT OR Apache-2.0 |
| etagere | 0.3.1 | MIT OR Apache-2.0 |
| euclid | 0.22.14 | MIT OR Apache-2.0 |
| event-listener | 5.4.2 | Apache-2.0 OR MIT |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT |
| exr | 1.74.3 | BSD-3-Clause |
| fastrand | 2.5.0 | Apache-2.0 OR MIT |
| fax | 0.2.7 | MIT |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 |
| fixedbitset | 0.5.9 | MIT OR Apache-2.0 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 |
| float-cmp | 0.9.0 | MIT |
| fluent-uri | 0.1.4 | MIT |
| flume | 0.12.0 | Apache-2.0 OR MIT |
| fnv | 1.0.7 | Apache-2.0 OR MIT |
| foldhash | 0.2.0 | Zlib |
| font-types | 0.12.7 | MIT OR Apache-2.0 |
| fontdb | 0.24.0 | MIT |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 |
| futf | 0.1.5 | MIT OR Apache-2.0 |
| futures | 0.3.34 | MIT OR Apache-2.0 |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 |
| futures-concurrency | 7.7.1 | MIT OR Apache-2.0 |
| futures-core | 0.3.34 | MIT OR Apache-2.0 |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 |
| futures-io | 0.3.34 | MIT OR Apache-2.0 |
| futures-lite | 2.7.0 | Apache-2.0 OR MIT |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 |
| futures-task | 0.3.34 | MIT OR Apache-2.0 |
| futures-util | 0.3.34 | MIT OR Apache-2.0 |
| generic-array | 0.14.7 | MIT |
| getrandom | 0.2.17 | MIT OR Apache-2.0 |
| getrandom | 0.3.4 | MIT OR Apache-2.0 |
| getrandom | 0.4.4 | MIT OR Apache-2.0 |
| gif | 0.14.2 | MIT OR Apache-2.0 |
| globset | 0.4.22 | Unlicense OR MIT |
| globwalk | 0.8.1 | MIT |
| gpui | 0.3.0 | Apache-2.0 |
| gpui-base | 1.1.0 | Apache-2.0 |
| gpui-component | 1.1.0 | Apache-2.0 |
| gpui-fast | 0.1.24 | Apache-2.0 |
| gpui-fast-d3d11 | 0.1.24 | Apache-2.0 |
| gpui-fast-platform | 0.1.24 | Apache-2.0 |
| gpui-fast-scheduler | 0.1.24 | Apache-2.0 |
| gpui-fast-windows | 0.1.24 | Apache-2.0 |
| gpui-kit | 1.1.0 | Apache-2.0 |
| gpui-kit-assets | 1.1.0 | Apache-2.0 |
| gpui_bench_metrics | 0.3.0 | Apache-2.0 |
| gpui_http_client | 0.3.0 | Apache-2.0 |
| gpui_platform | 0.3.0 | Apache-2.0 |
| gpui_platform_windows | 0.3.0 | Apache-2.0 |
| gpui_refineable | 0.3.0 | Apache-2.0 |
| gpui_renderer_d3d11 | 0.3.0 | Apache-2.0 |
| gpui_scheduler | 0.3.0 | Apache-2.0 |
| gpui_shared_string | 0.3.0 | Apache-2.0 |
| gpui_sum_tree | 0.3.0 | Apache-2.0 |
| gpui_util | 0.3.0 | Apache-2.0 |
| granit-parser | 1.3.0 | MIT OR Apache-2.0 |
| half | 2.7.1 | MIT OR Apache-2.0 |
| harfrust | 0.12.0 | MIT |
| hash32 | 0.3.1 | MIT OR Apache-2.0 |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 |
| heapless | 0.9.4 | MIT OR Apache-2.0 |
| hex | 0.4.3 | MIT OR Apache-2.0 |
| html5ever | 0.27.0 | MIT OR Apache-2.0 |
| http | 1.6.0 | MIT OR Apache-2.0 |
| http-body | 1.1.0 | MIT |
| httparse | 1.10.1 | MIT OR Apache-2.0 |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 |
| icu_collections | 2.4.0 | Unicode-3.0 |
| icu_locale_core | 2.4.0 | Unicode-3.0 |
| icu_locale_fallback | 2.4.0 | Unicode-3.0 |
| icu_locale_fallback_data | 2.4.0 | Unicode-3.0 |
| icu_normalizer | 2.4.0 | Unicode-3.0 |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 |
| icu_properties | 2.4.0 | Unicode-3.0 |
| icu_properties_data | 2.4.0 | Unicode-3.0 |
| icu_provider | 2.4.0 | Unicode-3.0 |
| icu_segmenter | 2.4.0 | Unicode-3.0 |
| icu_segmenter_data | 2.4.0 | Unicode-3.0 |
| idna | 1.1.0 | MIT OR Apache-2.0 |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT |
| ignore | 0.4.35 | Unlicense OR MIT |
| image | 0.25.10 | MIT OR Apache-2.0 |
| image-webp | 0.2.5 | MIT OR Apache-2.0 |
| imagesize | 0.15.0 | MIT |
| imgref | 1.12.3 | CC0-1.0 OR Apache-2.0 |
| indexmap | 2.15.0 | Apache-2.0 OR MIT |
| inout | 0.2.6 | MIT OR Apache-2.0 |
| inventory | 0.3.27 | MIT OR Apache-2.0 |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 |
| itertools | 0.11.0 | MIT OR Apache-2.0 |
| itertools | 0.13.0 | MIT OR Apache-2.0 |
| itertools | 0.14.0 | MIT OR Apache-2.0 |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| jiff | 0.2.46 | Unlicense OR MIT |
| jiff | 1.1.1 | Unlicense OR MIT |
| jiff-core | 0.1.8 | Unlicense OR MIT |
| jiff-core | 1.1.1 | Unlicense OR MIT |
| jiff-tzdb | 0.1.10 | Unlicense OR MIT |
| jiff-tzdb | 1.0.0 | Unlicense OR MIT |
| jiff-tzdb-platform | 0.1.3 | Unlicense OR MIT |
| jiff-tzdb-platform | 1.0.0 | Unlicense OR MIT |
| kurbo | 0.13.2 | Apache-2.0 OR MIT |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 |
| lebe | 0.5.3 | BSD-3-Clause |
| libc | 0.2.191 | MIT OR Apache-2.0 |
| libhac | 0.1.3 | MIT OR Apache-2.0 |
| libm | 0.2.16 | MIT |
| litemap | 0.8.3 | Unicode-3.0 |
| lock_api | 0.4.14 | MIT OR Apache-2.0 |
| log | 0.4.35 | MIT OR Apache-2.0 |
| loop9 | 0.1.5 | MIT |
| lsp-types | 0.97.0 | MIT |
| lyon_geom | 1.0.20 | MIT OR Apache-2.0 |
| lyon_path | 1.0.19 | MIT OR Apache-2.0 |
| lz4_flex | 0.14.2 | MIT |
| mac | 0.1.1 | MIT OR Apache-2.0 |
| markdown | 1.0.0 | MIT |
| markup5ever | 0.12.1 | MIT OR Apache-2.0 |
| markup5ever_rcdom | 0.3.0 | MIT OR Apache-2.0 |
| maybe-rayon | 0.1.1 | MIT |
| memchr | 2.8.4 | Unlicense OR MIT |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| moxcms | 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| multiversion | 0.8.1 | MIT OR Apache-2.0 |
| new_debug_unreachable | 1.0.6 | MIT |
| no_std_io2 | 0.9.4 | Apache-2.0 OR MIT |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT |
| nom | 8.0.0 | MIT |
| normpath | 1.5.2 | MIT OR Apache-2.0 |
| notify | 9.0.1 | CC0-1.0 |
| notify-types | 2.3.1 | MIT OR Apache-2.0 |
| ntapi | 0.4.3 | Apache-2.0 OR MIT |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 |
| num-bigint-dig | 0.8.6 | MIT OR Apache-2.0 |
| num-integer | 0.1.47 | MIT OR Apache-2.0 |
| num-iter | 0.1.46 | MIT OR Apache-2.0 |
| num-rational | 0.4.2 | MIT OR Apache-2.0 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| num_cpus | 1.17.0 | MIT OR Apache-2.0 |
| nxformat-packer | 1.0.4 | MIT |
| once_cell | 1.21.4 | MIT OR Apache-2.0 |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 |
| oorandom | 11.1.5 | MIT |
| page_size | 0.6.0 | MIT OR Apache-2.0 |
| parking | 2.2.1 | Apache-2.0 OR MIT |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 |
| pem-rfc7468 | 0.7.0 | Apache-2.0 OR MIT |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 |
| phf | 0.11.3 | MIT |
| phf_shared | 0.11.3 | MIT |
| pico-args | 0.5.0 | MIT |
| pin-project | 1.2.0 | Apache-2.0 OR MIT |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT |
| piper | 0.2.5 | MIT OR Apache-2.0 |
| pkcs1 | 0.7.5 | Apache-2.0 OR MIT |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT |
| plotters | 0.3.7 | MIT |
| plotters-backend | 0.3.7 | MIT |
| plotters-svg | 0.3.7 | MIT |
| png | 0.18.1 | MIT OR Apache-2.0 |
| polling | 3.12.0 | Apache-2.0 OR MIT |
| pollster | 0.2.5 | Apache-2.0 OR MIT |
| pollster | 0.4.0 | Apache-2.0 OR MIT |
| pollster | 1.0.3 | MIT OR Apache-2.0 |
| polycool | 0.4.0 | MIT OR Apache-2.0 |
| postage | 0.5.0 | MIT |
| potential_utf | 0.1.6 | Unicode-3.0 |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 |
| precomputed-hash | 0.1.1 | MIT |
| profiling | 1.0.18 | MIT OR Apache-2.0 |
| proptest | 1.12.0 | MIT OR Apache-2.0 |
| pxfm | 0.2.2 | BSD-3-Clause OR Apache-2.0 |
| qoi | 0.4.1 | MIT OR Apache-2.0 |
| quick-error | 1.2.3 | MIT OR Apache-2.0 |
| quick-error | 2.0.1 | MIT OR Apache-2.0 |
| rand | 0.10.5 | MIT OR Apache-2.0 |
| rand | 0.8.8 | MIT OR Apache-2.0 |
| rand | 0.9.5 | MIT OR Apache-2.0 |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 |
| rand_core | 0.10.1 | MIT OR Apache-2.0 |
| rand_core | 0.6.4 | MIT OR Apache-2.0 |
| rand_core | 0.9.5 | MIT OR Apache-2.0 |
| rand_xorshift | 0.5.0 | MIT OR Apache-2.0 |
| rav1e | 0.8.1 | BSD-2-Clause |
| ravif | 0.13.0 | BSD-3-Clause |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| rayon | 1.12.0 | MIT OR Apache-2.0 |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 |
| read-fonts | 0.41.0 | MIT OR Apache-2.0 |
| ref-cast | 1.0.27 | MIT OR Apache-2.0 |
| regex | 1.13.2 | MIT OR Apache-2.0 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 |
| resvg | 0.49.0 | Apache-2.0 OR MIT |
| rfd | 0.18.0 | MIT |
| rgb | 0.8.53 | MIT |
| ring | 0.17.14 | Apache-2.0 AND ISC |
| ropey | 2.0.0-beta.1 | MIT OR Apache-2.0 |
| roxmltree | 0.21.3 | MIT OR Apache-2.0 |
| rsa | 0.9.10 | MIT OR Apache-2.0 |
| rust-embed | 8.14.0 | MIT |
| rust-embed-utils | 8.14.0 | MIT |
| rust-i18n | 4.2.4 | MIT |
| rust-i18n-support | 4.2.4 | MIT |
| rustc-demangle | 0.1.28 | MIT OR Apache-2.0 |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 |
| rustls-webpki | 0.103.17 | ISC |
| rusty-fork | 0.3.1 | MIT OR Apache-2.0 |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 |
| same-file | 1.0.6 | Unlicense OR MIT |
| schemars | 1.2.3 | MIT |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 |
| seahash | 4.1.0 | MIT |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde-saphyr | 1.3.0 | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| serde_spanned | 0.6.9 | MIT OR Apache-2.0 |
| serde_urlencoded | 0.7.1 | MIT OR Apache-2.0 |
| sha1_smol | 1.0.1 | BSD-3-Clause |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| sha2 | 0.11.3 | MIT OR Apache-2.0 |
| signature | 2.2.0 | Apache-2.0 OR MIT |
| simd-adler32 | 0.3.10 | MIT |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 |
| similar | 2.7.0 | Apache-2.0 |
| simplecss | 0.2.2 | Apache-2.0 OR MIT |
| siphasher | 1.0.5 | MIT OR Apache-2.0 |
| skrifa | 0.44.0 | MIT OR Apache-2.0 |
| slab | 0.4.12 | MIT |
| slotmap | 1.1.1 | Zlib |
| smallvec | 1.16.7 | MIT OR Apache-2.0 |
| smol | 2.0.2 | Apache-2.0 OR MIT |
| smol_str | 0.3.7 | MIT OR Apache-2.0 |
| spin | 0.10.1 | MIT |
| spin | 0.9.9 | MIT |
| spki | 0.7.3 | Apache-2.0 OR MIT |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 |
| str_indices | 0.4.4 | MIT OR Apache-2.0 |
| strict-num | 0.1.1 | MIT |
| string_cache | 0.8.9 | MIT OR Apache-2.0 |
| strum | 0.28.0 | MIT |
| subtle | 2.6.1 | BSD-3-Clause |
| svg_fmt | 0.4.5 | MIT OR Apache-2.0 |
| svgtypes | 0.16.2 | Apache-2.0 OR MIT |
| sys-locale | 0.3.2 | MIT OR Apache-2.0 |
| sysinfo | 0.31.4 | MIT |
| taffy | 0.16.1 | MIT |
| target-features | 0.1.6 | MIT OR Apache-2.0 |
| tempfile | 3.27.0 | MIT OR Apache-2.0 |
| tendril | 0.4.3 | MIT OR Apache-2.0 |
| thiserror | 1.0.69 | MIT OR Apache-2.0 |
| thiserror | 2.0.21 | MIT OR Apache-2.0 |
| tiff | 0.11.3 | MIT |
| tiny-skia | 0.12.0 | BSD-3-Clause |
| tiny-skia-path | 0.12.0 | BSD-3-Clause |
| tinystr | 0.8.5 | Unicode-3.0 |
| tinytemplate | 1.2.1 | Apache-2.0 OR MIT |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT |
| toml | 0.8.23 | MIT OR Apache-2.0 |
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 |
| toml_edit | 0.22.27 | MIT OR Apache-2.0 |
| toml_write | 0.1.2 | MIT OR Apache-2.0 |
| tracing | 0.1.45 | MIT |
| tracing-core | 0.1.37 | MIT |
| triomphe | 0.1.17 | MIT OR Apache-2.0 |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 |
| twox-hash | 2.1.5 | MIT |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| unarray | 0.1.4 | MIT OR Apache-2.0 |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 |
| unicode-id | 0.3.7 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-linebreak | 0.1.5 | Apache-2.0 |
| unicode-script | 0.5.9 | MIT OR Apache-2.0 |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 |
| unicode-vo | 0.1.0 | MIT OR Apache-2.0 |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 |
| untrusted | 0.7.1 | ISC |
| untrusted | 0.9.0 | ISC |
| ureq | 3.6.0 | MIT OR Apache-2.0 |
| ureq-proto | 0.7.2 | MIT OR Apache-2.0 |
| url | 2.5.9 | MIT OR Apache-2.0 |
| usvg | 0.49.0 | Apache-2.0 OR MIT |
| utf-8 | 0.7.6 | MIT OR Apache-2.0 |
| utf8-zero | 0.8.1 | MIT OR Apache-2.0 |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT |
| utf_types | 1.0.0 | Apache-2.0 OR MIT |
| uuid | 1.29.3 | Apache-2.0 OR MIT |
| v_frame | 0.3.9 | BSD-2-Clause |
| wait-timeout | 0.2.1 | MIT OR Apache-2.0 |
| waker-fn | 1.2.0 | Apache-2.0 OR MIT |
| walkdir | 2.5.1 | Unlicense OR MIT |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 |
| web-time | 1.1.0 | MIT OR Apache-2.0 |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 |
| weezl | 0.1.12 | MIT OR Apache-2.0 |
| which | 8.0.7 | MIT |
| winapi | 0.3.9 | MIT OR Apache-2.0 |
| winapi-util | 0.1.11 | Unlicense OR MIT |
| windows | 0.57.0 | MIT OR Apache-2.0 |
| windows | 0.61.3 | MIT OR Apache-2.0 |
| windows | 0.62.2 | MIT OR Apache-2.0 |
| windows-capture | 1.5.0 | MIT |
| windows-collections | 0.2.0 | MIT OR Apache-2.0 |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 |
| windows-core | 0.57.0 | MIT OR Apache-2.0 |
| windows-core | 0.61.2 | MIT OR Apache-2.0 |
| windows-core | 0.62.2 | MIT OR Apache-2.0 |
| windows-future | 0.2.1 | MIT OR Apache-2.0 |
| windows-future | 0.3.2 | MIT OR Apache-2.0 |
| windows-implement | 0.57.0 | MIT OR Apache-2.0 |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 |
| windows-interface | 0.57.0 | MIT OR Apache-2.0 |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 |
| windows-link | 0.1.3 | MIT OR Apache-2.0 |
| windows-link | 0.101.0 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-numerics | 0.2.0 | MIT OR Apache-2.0 |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 |
| windows-registry | 0.6.1 | MIT OR Apache-2.0 |
| windows-result | 0.1.2 | MIT OR Apache-2.0 |
| windows-result | 0.3.4 | MIT OR Apache-2.0 |
| windows-result | 0.4.1 | MIT OR Apache-2.0 |
| windows-strings | 0.4.2 | MIT OR Apache-2.0 |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 |
| windows-threading | 0.1.0 | MIT OR Apache-2.0 |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 |
| winnow | 0.7.15 | MIT |
| writeable | 0.6.4 | Unicode-3.0 |
| xml5ever | 0.18.1 | MIT OR Apache-2.0 |
| xmlwriter | 0.1.0 | MIT |
| xxhash-rust | 0.8.21 | BSL-1.0 |
| y4m | 0.8.0 | MIT |
| yoke | 0.8.4 | Unicode-3.0 |
| zed-scap | 0.3.0 | MIT |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerofrom | 0.1.8 | Unicode-3.0 |
| zeroize | 1.9.2 | Apache-2.0 OR MIT |
| zerotrie | 0.2.5 | Unicode-3.0 |
| zerovec | 0.11.9 | Unicode-3.0 |
| zlib-rs | 0.6.10 | Zlib |
| zmij | 1.0.23 | MIT |
| zstd | 0.14.3 | BSD-3-Clause |
| zstd-safe | 8.4.0 | BSD-3-Clause |
| zstd-sys | 2.2.0+zstd.1.6.0 | BSD-3-Clause AND BSD-2-Clause |
| zune-core | 0.5.5 | MIT OR Apache-2.0 OR Zlib |
| zune-inflate | 0.2.55 | MIT OR Apache-2.0 OR Zlib |
| zune-jpeg | 0.5.17 | MIT OR Apache-2.0 OR Zlib |

## Only in the build for Linux

| Library | Version | License |
|---|---|---|
| accesskit_atspi_common | 0.19.1 | MIT OR Apache-2.0 |
| accesskit_atspi_common | 0.21.2 | MIT OR Apache-2.0 |
| accesskit_unix | 0.22.1 | MIT OR Apache-2.0 |
| accesskit_unix | 0.24.2 | MIT OR Apache-2.0 |
| addr2line | 0.27.1 | Apache-2.0 OR MIT |
| ahash | 0.8.17 | MIT OR Apache-2.0 |
| arg_enum_proc_macro | 0.3.4 | MIT |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 |
| ashpd | 0.13.13 | MIT |
| ashpd | 0.14.3 | MIT |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 |
| async-recursion | 1.2.0 | MIT OR Apache-2.0 |
| async-signal | 0.2.15 | Apache-2.0 OR MIT |
| async-trait | 0.1.92 | MIT OR Apache-2.0 |
| atspi | 0.29.0 | Apache-2.0 OR MIT |
| atspi-common | 0.13.0 | Apache-2.0 OR MIT |
| atspi-proxies | 0.13.0 | Apache-2.0 OR MIT |
| borsh-derive | 1.9.0 | Apache-2.0 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT |
| c-enum | 0.2.3 | MIT OR Apache-2.0 |
| calloop | 0.14.5 | MIT |
| calloop-wayland-source | 0.4.2 | MIT |
| cbc | 0.2.1 | MIT OR Apache-2.0 |
| codespan-reporting | 0.13.1 | Apache-2.0 |
| const-random | 0.1.20 | MIT OR Apache-2.0 |
| const-random-macro | 0.1.18 | MIT OR Apache-2.0 |
| convert_case | 0.10.0 | MIT |
| convert_case | 0.11.0 | MIT |
| cosmic-text | 0.19.0 | MIT OR Apache-2.0 |
| crunchy | 0.2.4 | MIT |
| derive_more-impl | 2.1.1 | MIT |
| dirs | 5.0.1 | MIT OR Apache-2.0 |
| dirs | 6.0.0 | MIT OR Apache-2.0 |
| dirs-sys | 0.4.1 | MIT OR Apache-2.0 |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 |
| dlib | 0.5.3 | MIT |
| document-features | 0.2.12 | MIT OR Apache-2.0 |
| downcast-rs | 1.2.1 | MIT OR Apache-2.0 |
| endi | 1.1.1 | MIT |
| enum-iterator-derive | 1.5.0 | 0BSD |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 |
| enumn | 0.1.14 | MIT OR Apache-2.0 |
| equator-macro | 0.4.2 | MIT |
| filedescriptor | 0.8.3 | MIT |
| float-ord | 0.3.2 | MIT OR Apache-2.0 |
| font-types | 0.11.3 | MIT OR Apache-2.0 |
| fontconfig-parser | 0.5.9 | MIT |
| fontdb | 0.23.0 | MIT |
| freetype-sys | 0.20.1 | MIT |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 |
| gethostname | 1.1.0 | Apache-2.0 |
| gimli | 0.34.1 | MIT OR Apache-2.0 |
| glob | 0.3.4 | MIT OR Apache-2.0 |
| glow | 0.18.0 | MIT OR Apache-2.0 OR Zlib |
| gpu-allocator | 0.28.0 | MIT OR Apache-2.0 |
| gpui-component-macros | 1.1.0 | Apache-2.0 |
| gpui-fast-linux | 0.1.24 | Apache-2.0 |
| gpui-fast-macros | 0.1.24 | Apache-2.0 |
| gpui-fast-wgpu | 0.1.24 | Apache-2.0 |
| gpui-macros | 0.3.0 | Apache-2.0 |
| gpui-pre-macros | 0.3.16 | Apache-2.0 |
| gpui_derive_refineable | 0.3.0 | Apache-2.0 |
| gpui_platform_linux | 0.3.0 | Apache-2.0 |
| gpui_renderer_wgpu | 0.3.0 | Apache-2.0 |
| harfrust | 0.5.2 | MIT |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 |
| heck | 0.5.0 | MIT OR Apache-2.0 |
| hkdf | 0.13.0 | MIT OR Apache-2.0 |
| hmac | 0.13.0 | MIT OR Apache-2.0 |
| inotify | 0.11.5 | ISC |
| inotify-sys | 0.1.8 | ISC |
| is-docker | 0.2.0 | MIT |
| is-wsl | 0.4.0 | MIT |
| jiff-static | 0.2.46 | Unlicense OR MIT |
| jiff-static | 1.1.1 | Unlicense OR MIT |
| khronos-egl | 6.0.0 | MIT OR Apache-2.0 |
| libloading | 0.8.9 | ISC |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| litrs | 1.1.0 | MIT OR Apache-2.0 |
| macro_rules_attribute | 0.2.3 | Apache-2.0 OR MIT OR Zlib |
| macro_rules_attribute-proc_macro | 0.2.3 | Apache-2.0 OR MIT OR Zlib |
| md-5 | 0.11.0 | MIT OR Apache-2.0 |
| memoffset | 0.9.1 | MIT |
| mime | 0.3.18 | MIT OR Apache-2.0 |
| mime_guess | 2.0.5 | MIT |
| mio | 1.2.6 | MIT |
| multiversion-macros | 0.8.1 | MIT OR Apache-2.0 |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT |
| naga | 31.0.1 | MIT OR Apache-2.0 |
| naga-types | 31.0.1 | MIT OR Apache-2.0 |
| noop_proc_macro | 0.3.0 | MIT |
| notify-rust | 4.19.1 | MIT OR Apache-2.0 |
| num | 0.4.3 | MIT OR Apache-2.0 |
| num-bigint-dig | 0.9.1 | MIT OR Apache-2.0 |
| num-complex | 0.4.6 | MIT OR Apache-2.0 |
| num-derive | 0.4.2 | MIT OR Apache-2.0 |
| object | 0.40.0 | Apache-2.0 OR MIT |
| oo7 | 0.7.3 | MIT |
| open | 5.4.5 | MIT |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 |
| option-ext | 0.2.0 | MPL-2.0 |
| ordered-float | 5.5.1 | MIT |
| ordered-stream | 0.2.1 | MIT OR Apache-2.0 |
| paste | 1.0.15 | MIT OR Apache-2.0 |
| pastey | 0.1.1 | MIT OR Apache-2.0 |
| pastey | 0.2.3 | MIT OR Apache-2.0 |
| pathfinder_geometry | 0.5.1 | MIT OR Apache-2.0 |
| pathfinder_simd | 0.5.7 | MIT OR Apache-2.0 |
| pbkdf2 | 0.13.0 | MIT OR Apache-2.0 |
| perf-event-data | 0.1.8 | MIT OR Apache-2.0 |
| perf-event-open-sys2 | 5.0.6 | MIT OR Apache-2.0 |
| perf-event2 | 0.7.4 | MIT OR Apache-2.0 |
| phf | 0.13.1 | MIT |
| phf | 0.14.0 | MIT |
| phf_generator | 0.13.1 | MIT |
| phf_generator | 0.14.0 | MIT |
| phf_macros | 0.13.1 | MIT |
| phf_macros | 0.14.0 | MIT |
| phf_shared | 0.13.1 | MIT |
| phf_shared | 0.14.0 | MIT |
| pin-project-internal | 1.2.0 | Apache-2.0 OR MIT |
| presser | 0.3.1 | MIT OR Apache-2.0 |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| profiling-procmacros | 1.0.18 | MIT OR Apache-2.0 |
| proptest-macro | 0.6.0 | MIT OR Apache-2.0 |
| quick-xml | 0.41.0 | MIT |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| rangemap | 1.10.0 | MIT OR Apache-2.0 |
| read-fonts | 0.37.0 | MIT OR Apache-2.0 |
| read-fonts | 0.47.0 | MIT OR Apache-2.0 |
| ref-cast-impl | 1.0.27 | MIT OR Apache-2.0 |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 |
| rust-embed-impl | 8.14.0 | MIT |
| rust-i18n-macro | 4.2.4 | MIT |
| rustc-hash | 1.1.0 | Apache-2.0 OR MIT |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT |
| rustversion | 1.0.23 | MIT OR Apache-2.0 |
| schemars_derive | 1.2.3 | MIT |
| scoped-tls | 1.0.1 | MIT OR Apache-2.0 |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only |
| serde_bytes | 0.11.19 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive_internals | 0.30.0 | MIT OR Apache-2.0 |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 |
| shellexpand | 3.1.2 | MIT OR Apache-2.0 |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 |
| simd_helpers | 0.1.1 | MIT |
| skrifa | 0.40.0 | MIT OR Apache-2.0 |
| skrifa | 0.50.0 | MIT OR Apache-2.0 |
| socket2 | 0.6.7 | MIT OR Apache-2.0 |
| spirv | 0.4.0+sdk-1.4.341.0 | Apache-2.0 |
| strum_macros | 0.28.0 | MIT |
| swash | 0.2.11 | Apache-2.0 OR MIT |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| synstructure | 0.14.0 | MIT |
| termcolor | 1.4.1 | Unlicense OR MIT |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 |
| tiny-keccak | 2.0.2 | CC0-1.0 |
| tokio | 1.55.0 | MIT |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| tracing-attributes | 0.1.32 | MIT |
| unicase | 2.10.0 | MIT OR Apache-2.0 |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 |
| wayland-backend | 0.3.17 | MIT |
| wayland-client | 0.31.15 | MIT |
| wayland-cursor | 0.31.14 | MIT |
| wayland-protocols | 0.32.13 | MIT |
| wayland-protocols-plasma | 0.3.12 | MIT |
| wayland-protocols-wlr | 0.3.12 | MIT |
| wayland-scanner | 0.31.11 | MIT |
| wayland-sys | 0.31.11 | MIT |
| wgpu | 31.0.1 | MIT OR Apache-2.0 |
| wgpu-core | 31.0.1 | MIT OR Apache-2.0 |
| wgpu-core-deps-linux-android-bsd | 31.0.1 | MIT OR Apache-2.0 |
| wgpu-hal | 31.0.1 | MIT OR Apache-2.0 |
| wgpu-naga-bridge | 31.0.1 | MIT OR Apache-2.0 |
| wgpu-sync | 31.0.1 | MIT OR Apache-2.0 |
| wgpu-types | 31.0.1 | MIT OR Apache-2.0 |
| winnow | 1.0.5 | MIT |
| x11 | 2.21.0 | MIT |
| x11rb | 0.13.2 | MIT OR Apache-2.0 |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 |
| xcb | 1.7.1 | MIT |
| xcursor | 0.3.12 | MIT |
| xkbcommon | 0.8.0 | MIT |
| xkbcommon | 0.9.0 | MIT |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib |
| yazi | 0.2.2 | Apache-2.0 OR MIT |
| yeslogic-fontconfig-sys | 6.0.2 | MIT |
| yoke-derive | 0.8.4 | Unicode-3.0 |
| zbus | 5.19.2 | MIT |
| zbus | 6.10.0 | MIT |
| zbus-lockstep | 0.5.2 | MIT |
| zbus-lockstep-macros | 0.5.2 | MIT |
| zbus_macros | 5.19.2 | MIT |
| zbus_macros | 6.11.0 | MIT |
| zbus_names | 4.3.5 | MIT |
| zbus_utils | 6.2.1 | MIT |
| zbus_xml | 5.2.1 | MIT |
| zcheapstr | 1.4.0 | MIT |
| zed-font-kit | 0.14.1-zed | MIT OR Apache-2.0 |
| zed-font-kit | 0.3.0 | MIT OR Apache-2.0 |
| zed-xim | 0.3.0 | MIT |
| zed-xim-ctext | 0.3.0 | MIT |
| zed-xim-parser | 0.3.0 | MIT |
| zeno | 0.3.3 | Apache-2.0 OR MIT |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerofrom-derive | 0.1.8 | Unicode-3.0 |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT |
| zerovec-derive | 0.11.7 | Unicode-3.0 |
| zgvariant | 2.0.0 | MIT |
| zgvariant_derive | 2.0.0 | MIT |
| zocket | 0.2.1 | MIT |
| zocket | 0.3.0 | MIT |
| zoter | 0.3.0 | MIT |
| zruntime | 0.3.1 | MIT |
| zvariant | 5.15.1 | MIT |
| zvariant_derive | 5.15.1 | MIT |
| zvariant_utils | 4.2.0 | MIT |

`option-ext` is used as it is. Its source is at <https://crates.io/crates/option-ext>.

## Only in the build for macOS

Of the libraries above, it has those of the engine.

| Library | Version | License |
|---|---|---|
| [Sparkle](https://sparkle-project.org) | 2.11.0 | MIT and others, see below |
| askama | 0.16.1 | MIT OR Apache-2.0 |
| askama_derive | 0.16.1 | MIT OR Apache-2.0 |
| askama_macros | 0.16.1 | MIT OR Apache-2.0 |
| askama_parser | 0.16.1 | MIT OR Apache-2.0 |
| basic-toml | 0.1.10 | MIT OR Apache-2.0 |
| block2 | 0.6.2 | MIT |
| camino | 1.2.6 | MIT OR Apache-2.0 |
| cargo-platform | 0.3.3 | MIT OR Apache-2.0 |
| cargo_metadata | 0.23.1 | MIT |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT |
| fs-err | 3.3.3 | MIT OR Apache-2.0 |
| goblin | 0.8.2 | MIT |
| minimal-lexical | 0.2.1 | MIT OR Apache-2.0 |
| nom | 7.1.3 | MIT |
| objc2 | 0.6.5 | MIT |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-encode | 4.1.0 | MIT |
| objc2-foundation | 0.3.2 | MIT |
| plain | 0.2.3 | MIT OR Apache-2.0 |
| scroll | 0.12.0 | MIT |
| scroll_derive | 0.12.1 | MIT |
| semver | 1.0.28 | MIT OR Apache-2.0 |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 |
| smawk | 0.3.3 | MIT |
| target-lexicon | 0.13.6 | Apache-2.0 WITH LLVM-exception |
| textwrap | 0.16.4 | MIT |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| uniffi | 0.33.0 | MPL-2.0 |
| uniffi_bindgen | 0.33.0 | MPL-2.0 |
| uniffi_core | 0.33.0 | MPL-2.0 |
| uniffi_internal_macros | 0.33.0 | MPL-2.0 |
| uniffi_macros | 0.33.0 | MPL-2.0 |
| uniffi_meta | 0.33.0 | MPL-2.0 |
| uniffi_parse_rs | 0.33.0 | MPL-2.0 |
| uniffi_pipeline | 0.33.0 | MPL-2.0 |
| uniffi_udl | 0.33.0 | MPL-2.0 |
| weedle2 | 5.0.0 | MIT |

The `uniffi` libraries are used as they are. Their source is at <https://github.com/mozilla/uniffi-rs/tree/v0.33.0>, and the MPL-2.0 is at <https://www.mozilla.org/MPL/2.0/>.

## Copyright notices

As they stand in the license files of the libraries. Libraries without a notice of their own are left out.

```text
adler2 2.0.1
  Copyright (C) Jonas Schievink <jonasschievink@gmail.com>
aes 0.9.4
  Copyright (c) 2018-2024 The RustCrypto Project Developers
  Copyright (c) 2018 Artyom Pavlov
aho-corasick 1.1.5
  Copyright (c) 2015 Andrew Gallant
aligned 0.4.3
  Copyright (c) 2017 Jorge Aparicio
aligned-vec 0.6.4
  Copyright (c) 2022 sarah
alloca 0.4.0
  Copyright (c) 2021 Adel Prokurov
annotate-snippets 0.12.18
  Copyright (c) Individual contributors
anstream 1.0.1
  Copyright (c) Individual contributors
anstyle 1.0.15
  Copyright (c) Individual contributors
anstyle-parse 1.0.1
  Copyright (c) Individual contributors
anstyle-query 1.1.6
  Copyright (c) Individual contributors
anstyle-wincon 3.0.12
  Copyright (c) Individual contributors
arc-swap 1.9.5
  Copyright (c) 2017 arc-swap developers
arraydeque 0.5.1
  Copyright (c) 2018 Andy Lok <andylokandy@hotmail.com>
arrayref 0.3.9
  Copyright (c) 2015 David Roundy <roundyd@physics.oregonstate.edu>
arrayvec 0.7.9
  Copyright (c) Ulrik Sverdrup "bluss" 2015-2023
as-slice 0.2.1
  Copyright (c) 2018 Jorge Aparicio
atomic 0.5.3
  Copyright (c) 2016 The Rust Project Developers
atomic-waker 1.1.2
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
av-scenechange 0.14.1
  Copyright (c) 2019 Multimedia and Rust
av1-grain 0.2.5
  Copyright (c) 2022-2022, the rav1e contributors
avif-serialize 0.8.9
  Copyright (c) 2020, Cloudflare, Inc.
backtrace 0.3.77
  Copyright (c) 2014 Alex Crichton
base62 2.3.0
  Copyright (c) 2015 François Bernier
base64 0.23.1
  Copyright (c) 2025 Alice Maz, Marshall Pierce
base64ct 1.8.3
  Copyright (c) 2014 Steve "Sc00bz" Thomas (steve at tobtu dot com)
  Copyright (c) 2021-2025 The RustCrypto Project Developers
bit-set 0.11.1
  Copyright (c) 2023 The Rust Project Developers
bit-vec 0.10.2
  Copyright (c) 2023 The Rust Project Developers
bit_field 0.10.4
  Copyright (c) 2016 Philipp Oppermann
bitflags 1.3.2
  Copyright (c) 2014 The Rust Project Developers
bitflags 2.13.2
  Copyright (c) 2014 The Rust Project Developers
bitstream-io 4.10.0
  Copyright (c) 2017 Brian Langenberger
block-buffer 0.10.4
  Copyright (c) 2018-2019 The RustCrypto Project Developers
block-buffer 0.12.3
  Copyright (c) 2018-2025 The RustCrypto Project Developers
block-padding 0.4.2
  Copyright (c) 2018-2025 The RustCrypto Project Developers
bstr 1.14.0
  Copyright (c) 2018-2019 Andrew Gallant
bytemuck 1.25.2
  Copyright (c) 2019 Daniel "Lokathor" Gee.
byteorder 1.5.1
  Copyright (c) 2015 Andrew Gallant
byteorder-lite 0.1.0
  Copyright (c) 2015 Andrew Gallant
bytes 1.12.2
  Copyright (c) 2018 Carl Lerche
cast 0.3.0
  Copyright (c) 2014-2017 Jorge Aparicio
cfg-if 1.0.5
  Copyright (c) 2014 Alex Crichton
chacha20 0.10.2
  Copyright (c) 2019-2026 The RustCrypto Project Developers
cipher 0.5.3
  Copyright (c) 2016-2025 RustCrypto Developers
clap 4.6.10
  Copyright (c) Individual contributors
clap_builder 4.6.10
  Copyright (c) Individual contributors
clap_lex 1.1.2
  Copyright (c) Individual contributors
cmov 0.5.4
  Copyright (c) 2022-2026 The RustCrypto Project Developers
color_quant 1.1.0
  Copyright (c) 2016 PistonDevelopers
colorchoice 1.0.6
  Copyright (c) Individual contributors
const-oid 0.10.3
  Copyright (c) 2020-2026 The RustCrypto Project Developers
const-oid 0.9.6
  Copyright (c) 2020-2022 The RustCrypto Project Developers
core_detect 1.0.0
  Copyright (c) 2017-2020 The Rust Project Developers
core_maths 0.1.1
  Copyright (c) 2024 Robert Bastian
cpubits 0.1.1
  Copyright (c) 2023-2026 The RustCrypto Project Developers
cpufeatures 0.2.17
  Copyright (c) 2020-2025 The RustCrypto Project Developers
cpufeatures 0.3.2
  Copyright (c) 2020-2026 The RustCrypto Project Developers
crc32fast 1.5.6
  Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors
criterion 0.8.2
  Copyright (c) 2014 Jorge Aparicio
criterion-plot 0.8.2
  Copyright (c) 2014 Jorge Aparicio
crossbeam-deque 0.8.8
  Copyright (c) 2019 The Crossbeam Project Developers
crossbeam-epoch 0.9.21
  Copyright (c) 2019 The Crossbeam Project Developers
crossbeam-queue 0.3.14
  Copyright (c) 2019 The Crossbeam Project Developers
crossbeam-utils 0.8.23
  Copyright (c) 2019 The Crossbeam Project Developers
crypto-common 0.1.7
  Copyright (c) 2021 RustCrypto Developers
crypto-common 0.2.2
  Copyright (c) 2021-2026 RustCrypto Developers
ctutils 0.4.9
  Copyright (c) 2025-2026 The RustCrypto Project Developers
data-url 0.3.2
  Copyright (c) 2013-2025 The rust-url developers
der 0.7.10
  Copyright (c) 2020-2023 The RustCrypto Project Developers
derive_more 2.1.1
  Copyright (c) 2016 Jelte Fennema
digest 0.10.7
  Copyright (c) 2017 Artyom Pavlov
digest 0.11.3
  Copyright (c) 2017-2025 RustCrypto Developers
  Copyright (c) 2017 Artyom Pavlov
either 1.19.0
  Copyright (c) 2015
encoding_rs 0.8.44
  Copyright Mozilla Foundation
  Copyright © WHATWG (Apple, Google, Mozilla, Microsoft).
encoding_rs_io 0.1.8
  Copyright (c) 2015 Andrew Gallant
enum-iterator 2.3.0
  Copyright (c) 2018 Stephane Raux
env_filter 2.1.0
  Copyright (c) Individual contributors
env_logger 0.11.13
  Copyright (c) Individual contributors
equator 0.4.2
  Copyright (c) 2023 sarah
equivalent 1.0.3
  Copyright (c) 2016--2023
errno 0.3.15
  Copyright (c) 2014 Chris Wong
etagere 0.2.15
  Copyright 2020 Nicolas Silva
  Copyright (c) 2020 Nicolas Silva
etagere 0.3.1
  Copyright 2020 Nicolas Silva
  Copyright (c) 2020 Nicolas Silva
euclid 0.22.14
  Copyright (c) 2012-2013 Mozilla Foundation
exr 1.74.3
  Copyright (c) Contributors to the OpenEXR Project. All rights reserved.
  Copyright (c) Contributors to the exrs Project. All rights reserved.
fax 0.2.7
  Copyright © 2021 The pdf-rs contributers.
fixedbitset 0.5.9
  Copyright (c) 2015-2017
flate2 1.1.11
  Copyright (c) 2014-2026 Alex Crichton
float-cmp 0.9.0
  Copyright (c) 2014-2020 Optimal Computing (NZ) Ltd
fluent-uri 0.1.4
  Copyright (c) 2021 Scallop Ye
fnv 1.0.7
  Copyright (c) 2017 Contributors
foldhash 0.2.0
  Copyright (c) 2024 Orson Peters
font-types 0.12.7
  Copyright (c) 2019 Fontations Developers
fontdb 0.24.0
  Copyright (c) 2020 Yevhenii Reizner
form_urlencoded 1.2.3
  Copyright (c) 2013-2016 The rust-url developers
futf 0.1.5
  Copyright (c) 2015 Keegan McAllister
futures 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-channel 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-concurrency 7.7.1
  Copyright (c) 2020 Yoshua Wuyts
futures-core 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-executor 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-io 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-lite 2.7.0
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-sink 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-task 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
futures-util 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
generic-array 0.14.7
  Copyright (c) 2015 Bartłomiej Kamiński
getrandom 0.2.17
  Copyright (c) 2018-2024 The rust-random Project Developers
  Copyright (c) 2014 The Rust Project Developers
getrandom 0.3.4
  Copyright (c) 2018-2025 The rust-random Project Developers
  Copyright (c) 2014 The Rust Project Developers
getrandom 0.4.4
  Copyright (c) 2018-2026 The rust-random Project Developers
  Copyright (c) 2014 The Rust Project Developers
gif 0.14.2
  Copyright (c) 2015 nwin
globset 0.4.22
  Copyright (c) 2015 Andrew Gallant
globwalk 0.8.1
  Copyright (c) 2017 Gilad Naaman
gpui 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui-base 1.1.0
  Copyright 2024 - 2026 Longbridge <https://longbridge.com>
gpui-component 1.1.0
  Copyright 2024 - 2026 Longbridge <https://longbridge.com>
gpui-fast 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-fast-d3d11 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-fast-platform 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-fast-scheduler 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-fast-windows 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-kit-assets 1.1.0
  Copyright (c) 2026 Lucide Icons and Contributors
  Copyright (c) 2013-present Cole Bemis
gpui_bench_metrics 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_http_client 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_platform 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_platform_windows 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_refineable 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_renderer_d3d11 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_scheduler 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_shared_string 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_sum_tree 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_util 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
harfrust 0.12.0
  Copyright (c) HarfBuzz developers
  Copyright (c) 2020 Yevhenii Reizner
hash32 0.3.1
  Copyright (c) 2018 Jorge Aparicio
hashbrown 0.16.1
  Copyright (c) 2016 Amanieu d'Antras
hashbrown 0.17.2
  Copyright (c) 2016 Amanieu d'Antras
heapless 0.9.4
  Copyright (c) 2017 Jorge Aparicio
hex 0.4.3
  Copyright (c) 2013-2014 The Rust Project Developers.
  Copyright (c) 2015-2020 The rust-hex Developers
html5ever 0.27.0
  Copyright (c) 2014 The html5ever Project Developers
http 1.6.0
  Copyright (c) 2017 http-rs authors
http-body 1.1.0
  Copyright (c) 2019-2026 Sean McArthur & Hyper Contributors
hybrid-array 0.4.16
  Copyright (c) 2022-2026 The RustCrypto Project Developers
icu_collections 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_locale_core 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_locale_fallback 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_locale_fallback_data 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_normalizer 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_normalizer_data 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_properties 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_properties_data 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_provider 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_segmenter 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
icu_segmenter_data 2.4.0
  Copyright © 2020-2024 Unicode, Inc.
idna 1.1.0
  Copyright (c) 2013-2025 The rust-url developers
idna_adapter 1.2.2
  Copyright (c) The rust-url developers
ignore 0.4.35
  Copyright (c) 2015 Andrew Gallant
imagesize 0.15.0
  Copyright (c) 2017 Maiddog
indexmap 2.15.0
  Copyright (c) 2016--2017
inout 0.2.6
  Copyright (c) 2022-2025 The RustCrypto Project Developers
  Copyright (c) 2022 Artyom Pavlov
is_terminal_polyfill 1.70.2
  Copyright (c) Individual contributors
itertools 0.11.0
  Copyright (c) 2015
itertools 0.13.0
  Copyright (c) 2015
itertools 0.14.0
  Copyright (c) 2015
jiff 0.2.46
  Copyright (c) 2015 Andrew Gallant
jiff 1.1.1
  Copyright (c) 2015 Andrew Gallant
jiff-core 0.1.8
  Copyright (c) 2015 Andrew Gallant
jiff-core 1.1.1
  Copyright (c) 2015 Andrew Gallant
jiff-tzdb 0.1.10
  Copyright (c) 2015 Andrew Gallant
jiff-tzdb 1.0.0
  Copyright (c) 2015 Andrew Gallant
jiff-tzdb-platform 0.1.3
  Copyright (c) 2015 Andrew Gallant
jiff-tzdb-platform 1.0.0
  Copyright (c) 2015 Andrew Gallant
kurbo 0.13.2
  Copyright (c) 2018 Raph Levien
lebe 0.5.3
  Copyright (c) 2022 Contributors to the lebe Project. All rights reserved.
libc 0.2.191
  Copyright (c) The Rust Project Developers
litemap 0.8.3
  Copyright © 2020-2024 Unicode, Inc.
lock_api 0.4.14
  Copyright (c) 2016 The Rust Project Developers
log 0.4.35
  Copyright (c) 2014 The Rust Project Developers
lsp-types 0.97.0
  Copyright (c) 2016 Markus Westerlind
lz4_flex 0.14.2
  Copyright (c) 2020 Pascal Seitz
markdown 1.0.0
  Copyright (c) 2022 Titus Wormer <tituswormer@gmail.com>
markup5ever 0.12.1
  Copyright (c) 2014 The html5ever Project Developers
markup5ever_rcdom 0.3.0
  Copyright (c) 2014 The html5ever Project Developers
maybe-rayon 0.1.1
  Copyright (c) 2021 Joshua Holmer
memchr 2.8.4
  Copyright (c) 2015 Andrew Gallant
memmap2 0.9.12
  Copyright (c) 2020 Yevhenii Reizner
  Copyright (c) 2015 Dan Burkert
miniz_oxide 0.8.9
  Copyright 2013-2014 RAD Game Tools and Valve Software
  Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
  Copyright (c) 2017 Frommi
  Copyright (c) 2017-2024 oyvindln
  Copyright (c) 2020 Frommi
miniz_oxide 0.9.1
  Copyright 2013-2014 RAD Game Tools and Valve Software
  Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
  Copyright (c) 2017 Frommi
  Copyright (c) 2017-2024 oyvindln
  Copyright (c) 2020 Frommi
moxcms 0.8.2
  Copyright 2024 Radzivon Bartoshyk
  Copyright (c) Radzivon Bartoshyk. All rights reserved.
multiversion 0.8.1
  Copyright 2019 Caleb Zulawski
new_debug_unreachable 1.0.6
  Copyright (c) 2015 Jonathan Reem
no_std_io2 0.9.4
  Copyright (c) 2020-2021  Brendan Molloy <brendan@bbqsrc.net>
nohash-hasher 0.2.0
  Copyright 2018 Parity Technologies (UK) Ltd.
nom 8.0.0
  Copyright (c) 2014-2019 Geoffroy Couprie
normpath 1.5.2
  Copyright (c) 2020 dylni (https://github.com/dylni)
notify-types 2.3.1
  Copyright (c) 2023 Notify Contributors
num-bigint 0.4.8
  Copyright (c) 2014 The Rust Project Developers
num-bigint-dig 0.8.6
  Copyright (c) 2014 The Rust Project Developers
num-integer 0.1.47
  Copyright (c) 2014 The Rust Project Developers
num-iter 0.1.46
  Copyright (c) 2014 The Rust Project Developers
num-rational 0.4.2
  Copyright (c) 2014 The Rust Project Developers
num-traits 0.2.19
  Copyright (c) 2014 The Rust Project Developers
num_cpus 1.17.0
  Copyright (c) 2015-2025 Sean McArthur
nxformat-packer 1.0.4
  Copyright (c) 2026 fab918
  Copyright (C) 2011-2020, Yann Collet.
once_cell_polyfill 1.70.2
  Copyright (c) Individual contributors
oorandom 11.1.5
  Copyright (c) 2019 Simon Heath
page_size 0.6.0
  Copyright (c) 2014 The Rust Project Developers
parking 2.2.1
  Copyright 2014-2020 The Rust Project Developers
parking_lot 0.12.5
  Copyright (c) 2016 The Rust Project Developers
parking_lot_core 0.9.12
  Copyright (c) 2016 The Rust Project Developers
pem-rfc7468 0.7.0
  Copyright (c) 2021 The RustCrypto Project Developers
percent-encoding 2.3.2
  Copyright (c) 2013-2025 The rust-url developers
phf 0.11.3
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_shared 0.11.3
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
pico-args 0.5.0
  Copyright (c) 2019 Yevhenii Reizner
pkcs1 0.7.5
  Copyright (c) 2021-2023 The RustCrypto Project Developers
pkcs8 0.10.2
  Copyright (c) 2020-2023 The RustCrypto Project Developers
png 0.18.1
  Copyright (c) 2015 nwin
pollster 0.2.5
  Copyright (c) 2020-2021 Joshua Barretto
pollster 0.4.0
  Copyright (c) 2020-2021 Joshua Barretto
pollster 1.0.3
  Copyright (c) 2020-2021 Joshua Barretto
polycool 0.4.0
  Copyright (c) 2018 Raph Levien
postage 0.5.0
  Copyright (c) 2022 Austin Jones
potential_utf 0.1.6
  Copyright © 2020-2024 Unicode, Inc.
ppv-lite86 0.2.21
  Copyright (c) 2019 The CryptoCorrosion Contributors
precomputed-hash 0.1.1
  Copyright (c) 2017 Emilio Cobos Álvarez
proptest 1.12.0
  Copyright (c) 2016 FullContact, Inc
pxfm 0.2.2
  Copyright 2024 Radzivon Bartoshyk
  Copyright (c) Radzivon Bartoshyk. All rights reserved.
qoi 0.4.1
  Copyright (c) 2022 Ivan Smirnov
quick-error 1.2.3
  Copyright (c) 2015 The quick-error Developers
quick-error 2.0.1
  Copyright (c) 2015 The quick-error Developers
rand 0.10.5
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rand 0.8.8
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rand 0.9.5
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rand_chacha 0.3.1
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rand_chacha 0.9.0
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rand_core 0.10.1
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright (c) 2018-2026 The Rand Project Developers
rand_core 0.6.4
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rand_core 0.9.5
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rand_xorshift 0.5.0
  Copyrights in the Rand project are retained by their contributors. No
  copyright assignment is required to contribute to the Rand project.
  Copyright 2018 Developers of the Rand project
  Copyright (c) 2014 The Rust Project Developers
rav1e 0.8.1
  Copyright (c) 2017-2023, the rav1e contributors
ravif 0.13.0
  Copyright (c) 2020, Kornel
raw-window-handle 0.6.2
  Copyright (c) 2019 Osspial
  Copyright (c) 2020 Osspial
rayon 1.12.0
  Copyright (c) 2010 The Rust Project Developers
rayon-core 1.13.0
  Copyright (c) 2010 The Rust Project Developers
read-fonts 0.41.0
  Copyright (c) 2019 Fontations Developers
regex 1.13.2
  Copyright (c) 2014 The Rust Project Developers
regex-automata 0.4.19
  Copyright (c) 2014 The Rust Project Developers
regex-syntax 0.8.12
  Copyright (c) 2014 The Rust Project Developers
resvg 0.49.0
  Copyright 2017 the Resvg Authors
rfd 0.18.0
  Copyright (c) 2022 Bartłomiej Maryńczak
rgb 0.8.53
  Copyright (c) 2019 Kornel
ropey 2.0.0-beta.1
  Copyright (c) 2023 Nathan Vegdahl
roxmltree 0.21.3
  Copyright (c) 2018 Yevhenii Reizner
rust-embed 8.14.0
  Copyright (c) 2018 pyros2097
rust-embed-utils 8.14.0
  Copyright (c) 2018 pyros2097
rust-i18n 4.2.4
  Copyright (c) 2021 Longbridge
rustc-demangle 0.1.28
  Copyright (c) 2014 Alex Crichton
rustix 1.1.6
  Copyrights in the `rustix` project are retained by their contributors.
rusty-fork 0.3.1
  Copyright (c) 2016 FullContact, Inc
same-file 1.0.6
  Copyright (c) 2017 Andrew Gallant
schemars 1.2.3
  Copyright (c) 2019 Graham Esau
scopeguard 1.2.0
  Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers
serde_spanned 0.6.9
  Copyright (c) Individual contributors
serde_urlencoded 0.7.1
  Copyright (c) 2016 Anthony Ramine
sha1_smol 1.0.1
  Copyright (c) 2018, the respective contributors, as shown by the AUTHORS file.
  Copyright (c) 2006-2009 Graydon Hoare
  Copyright (c) 2009-2013 Mozilla Foundation
sha2 0.10.9
  Copyright (c) 2006-2009 Graydon Hoare
  Copyright (c) 2009-2013 Mozilla Foundation
  Copyright (c) 2016 Artyom Pavlov
sha2 0.11.3
  Copyright (c) 2016-2026 The RustCrypto Project Developers
  Copyright (c) 2016 Artyom Pavlov
  Copyright (c) 2009-2013 Mozilla Foundation
  Copyright (c) 2006-2009 Graydon Hoare
signature 2.2.0
  Copyright (c) 2018-2023 RustCrypto Developers
simd-adler32 0.3.10
  Copyright (c) [2021] [Marvin Countryman]
simplecss 0.2.2
  Copyright (c) 2018 Reizner Evgeniy
siphasher 1.0.5
  Copyright 2012-2016 The Rust Project Developers.
  Copyright 2016-2026 Frank Denis.
skrifa 0.44.0
  Copyright (c) 2019 Fontations Developers
slab 0.4.12
  Copyright (c) 2019 Carl Lerche
slotmap 1.1.1
  Copyright (c) 2021 Orson Peters <orsonpeters@gmail.com>
smallvec 1.16.7
  Copyright (c) 2018 The Servo Project Developers
spin 0.10.1
  Copyright (c) 2014 Mathijs van de Nes
spin 0.9.9
  Copyright (c) 2014 Mathijs van de Nes
spki 0.7.3
  Copyright (c) 2021-2023 The RustCrypto Project Developers
stable_deref_trait 1.2.1
  Copyright (c) 2017 Robert Grosse
static_assertions 1.1.0
  Copyright (c) 2017 Nikolai Vazquez
strict-num 0.1.1
  Copyright (c) 2022 Yevhenii Reizner
string_cache 0.8.9
  Copyright (c) 2012-2013 Mozilla Foundation
strum 0.28.0
  Copyright (c) 2019 Peter Glotfelty
subtle 2.6.1
  Copyright (c) 2016-2017 Isis Agora Lovecruft, Henry de Valence. All rights reserved.
  Copyright (c) 2016-2024 Isis Agora Lovecruft. All rights reserved.
svgtypes 0.16.2
  Copyright (c) 2018 Yevhenii Reizner
sys-locale 0.3.2
  Copyright (c) 2021 1Password
sysinfo 0.31.4
  Copyright (c) 2015 Guillaume Gomez
target-features 0.1.6
  Copyright 2022 Caleb Zulawski
tempfile 3.27.0
  Copyright (c) 2015 Steven Allen
tendril 0.4.3
  Copyright (c) 2015 Keegan McAllister
tiff 0.11.3
  Copyright (c) 2018 PistonDevelopers
tiny-skia 0.12.0
  Copyright (c) 2011 Google Inc. All rights reserved.
  Copyright (c) 2020 Yevhenii Reizner All rights reserved.
tiny-skia-path 0.12.0
  Copyright (c) 2011 Google Inc. All rights reserved.
  Copyright (c) 2020 Yevhenii Reizner All rights reserved.
tinystr 0.8.5
  Copyright © 2020-2024 Unicode, Inc.
tinytemplate 1.2.1
  Copyright (c) 2019 Brook Heisler
tinyvec 1.13.3
  Copyright (c) 2019 Daniel "Lokathor" Gee.
toml 0.8.23
  Copyright (c) Individual contributors
toml_datetime 0.6.11
  Copyright (c) Individual contributors
toml_edit 0.22.27
  Copyright (c) Individual contributors
toml_write 0.1.2
  Copyright (c) Individual contributors
tracing 0.1.45
  Copyright (c) 2019 Tokio Contributors
tracing-core 0.1.37
  Copyright (c) 2019 Tokio Contributors
triomphe 0.1.17
  Copyright (c) 2019 Manish Goregaokar
ttf-parser 0.25.1
  Copyright (c) 2018 Yevhenii Reizner
twox-hash 2.1.5
  Copyright (c) 2015 Jake Goulding
typenum 1.20.1
  Copyright (c) 2014 Paho Lurie-Gregg
unarray 0.1.4
  Copyright (c) [year] [fullname]
unicode-bidi 0.3.18
  Copyright (c) 2015 The Rust Project Developers
unicode-id 0.3.7
  Copyright (c) 2015 The Rust Project Developers
unicode-ident 1.0.27
  Copyright © 1991-2023 Unicode, Inc.
unicode-script 0.5.9
  Copyright (c) 2019 Manish Goregaokar
unicode-segmentation 1.14.0
  Copyright (c) 2015 The Rust Project Developers
unicode-vo 0.1.0
  Copyright (c) 2018 Reizner Evgeniy
unicode-width 0.2.3
  Copyright (c) 2015 The Rust Project Developers
url 2.5.9
  Copyright (c) 2013-2025 The rust-url developers
usvg 0.49.0
  Copyright 2017 the Resvg Authors
utf8_iter 1.1.0
  Copyright Mozilla Foundation
utf8parse 0.2.2
  Copyright (c) 2016 Joe Wilm
utf_types 1.0.0
  Copyright Mozilla Foundation
uuid 1.29.3
  Copyright (c) 2014 The Rust Project Developers
  Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon
v_frame 0.3.9
  Copyright (c) 2017-2022, the rav1e contributors
wait-timeout 0.2.1
  Copyright (c) 2014 Alex Crichton
walkdir 2.5.1
  Copyright (c) 2015 Andrew Gallant
wasm-bindgen 0.2.130
  Copyright (c) 2014 Alex Crichton
wasm-bindgen-shared 0.2.130
  Copyright (c) 2014 Alex Crichton
web-time 1.1.0
  Copyright (c) 2023 dAxpeDDa
weezl 0.1.12
  Copyright (c) HeroicKatora 2020
which 8.0.7
  Copyright (c) 2015 fangyuanziti
winapi 0.3.9
  Copyright (c) 2015-2018 The winapi-rs Developers
winapi-util 0.1.11
  Copyright (c) 2017 Andrew Gallant
windows 0.57.0
  Copyright (c) Microsoft Corporation.
windows 0.61.3
  Copyright (c) Microsoft Corporation.
windows 0.62.2
  Copyright (c) Microsoft Corporation.
windows-capture 1.5.0
  Copyright (c) 2023 NiiightmareXD
windows-collections 0.2.0
  Copyright (c) Microsoft Corporation.
windows-collections 0.3.2
  Copyright (c) Microsoft Corporation.
windows-core 0.57.0
  Copyright (c) Microsoft Corporation.
windows-core 0.61.2
  Copyright (c) Microsoft Corporation.
windows-core 0.62.2
  Copyright (c) Microsoft Corporation.
windows-future 0.2.1
  Copyright (c) Microsoft Corporation.
windows-future 0.3.2
  Copyright (c) Microsoft Corporation.
windows-link 0.1.3
  Copyright (c) Microsoft Corporation.
windows-link 0.101.0
  Copyright (c) Microsoft Corporation.
windows-link 0.2.1
  Copyright (c) Microsoft Corporation.
windows-numerics 0.2.0
  Copyright (c) Microsoft Corporation.
windows-numerics 0.3.1
  Copyright (c) Microsoft Corporation.
windows-registry 0.6.1
  Copyright (c) Microsoft Corporation.
windows-result 0.1.2
  Copyright (c) Microsoft Corporation.
windows-result 0.3.4
  Copyright (c) Microsoft Corporation.
windows-result 0.4.1
  Copyright (c) Microsoft Corporation.
windows-strings 0.4.2
  Copyright (c) Microsoft Corporation.
windows-strings 0.5.1
  Copyright (c) Microsoft Corporation.
windows-sys 0.101.0
  Copyright (c) Microsoft Corporation.
windows-sys 0.61.2
  Copyright (c) Microsoft Corporation.
windows-targets 0.52.6
  Copyright (c) Microsoft Corporation.
windows-threading 0.1.0
  Copyright (c) Microsoft Corporation.
windows-threading 0.2.1
  Copyright (c) Microsoft Corporation.
windows_x86_64_msvc 0.52.6
  Copyright (c) Microsoft Corporation.
writeable 0.6.4
  Copyright © 2020-2024 Unicode, Inc.
xml5ever 0.18.1
  Copyright (c) 2014 The html5ever Project Developers
xmlwriter 0.1.0
  Copyright (c) 2019 Reizner Evgeniy
y4m 0.8.0
  Copyright (c) 2015-2019 PistonDevelopers
  Copyright (c) 2019 image-rs contributors
yoke 0.8.4
  Copyright © 2020-2024 Unicode, Inc.
zed-scap 0.3.0
  Copyright (c) 2024 Siddharth Jha
zerocopy 0.8.66
  Copyright 2019 The Fuchsia Authors.
  Copyright 2023 The Fuchsia Authors
zerofrom 0.1.8
  Copyright © 2020-2024 Unicode, Inc.
zeroize 1.9.2
  Copyright (c) 2018-2026 The RustCrypto Project Developers
zerotrie 0.2.5
  Copyright © 2020-2024 Unicode, Inc.
zerovec 0.11.9
  Copyright © 2020-2024 Unicode, Inc.
zstd 0.14.3
  Copyright (c) 2026, Alexandre Bury
zstd-safe 8.4.0
  Copyright (c) 2026, Alexandre Bury
zstd-sys 2.2.0+zstd.1.6.0
  Copyright (c) 2026, Alexandre Bury
  Copyright (C) 2013-2016, Yann Collet.
  Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.
zune-core 0.5.5
  Copyright (c) zune-image developers
zune-inflate 0.2.55
  Copyright (c) zune-image developers
zune-jpeg 0.5.17
  Copyright (c) zune-image developers
addr2line 0.27.1
  Copyright (c) 2016-2018 The gimli Developers
ahash 0.8.17
  Copyright (c) 2018 Tom Kaitchuck
arg_enum_proc_macro 0.3.4
  Copyright (c) 2018 Luca Barbato
as-raw-xcb-connection 1.0.1
  Copyright 2019 as-raw-xcb-connection Contributers
ash 0.38.0+1.3.281
  Copyright 2016 Maik Klein
  Copyright (c) 2016 ASH
ashpd 0.13.13
  Copyright (c) 2020 Bilal Elmoussaoui
ashpd 0.14.3
  Copyright (c) 2020 Bilal Elmoussaoui
async-broadcast 0.7.2
  Copyright 2020 Yoshua Wuyts
  Copyright (c) 2020 Yoshua Wuyts
atspi 0.29.0
  Copyright (c) 2022 Tait Hoyem <tait@tait.tech>
atspi-common 0.13.0
  Copyright (c) 2022 Tait Hoyem <tait@tait.tech>
atspi-proxies 0.13.0
  Copyright (c) 2022 Tait Hoyem <tait@tait.tech>
borsh-derive 1.9.0
  Copyright 2019 Near
bumpalo 3.20.4
  Copyright (c) 2019 Nick Fitzgerald
bytemuck_derive 1.12.1
  Copyright (c) 2019 Daniel "Lokathor" Gee.
calloop 0.14.5
  Copyright (c) 2018 Victor Berger
calloop-wayland-source 0.4.2
  Copyright (c) 2023 Kirill Chibisov
cbc 0.2.1
  Copyright (c) 2018-2022 RustCrypto Developers
  Copyright (c) 2018 Artyom Pavlov
const-random 0.1.20
  Copyright (c) 2016 Amanieu d'Antras
const-random-macro 0.1.18
  Copyright (c) 2016 Amanieu d'Antras
convert_case 0.10.0
  Copyright (c) 2025 rutrum
convert_case 0.11.0
  Copyright (c) 2025 rutrum
cosmic-text 0.19.0
  Copyright (c) 2022 System76
crunchy 0.2.4
  Copyright 2017-2023 Eira Fransham.
derive_more-impl 2.1.1
  Copyright (c) 2016 Jelte Fennema
dirs 5.0.1
  Copyright (c) 2018-2019 dirs-rs contributors
dirs 6.0.0
  Copyright (c) 2018-2019 dirs-rs contributors
dirs-sys 0.4.1
  Copyright (c) 2018-2019 dirs-rs contributors
dirs-sys 0.5.0
  Copyright (c) 2018-2019 dirs-rs contributors
dlib 0.5.3
  Copyright (c) 2015 Victor Berger
document-features 0.2.12
  Copyright (c) 2020 Olivier Goffart <ogoffart@sixtyfps.io>
downcast-rs 1.2.1
  Copyright (c) 2020 Ashish Myles and contributors
enum-iterator-derive 1.5.0
  Copyright (c) 2018 Stephane Raux
enumflags2 0.7.12
  Copyright 2017-2023 Maik Klein, Maja Kądziołka
  Copyright (c) 2017-2023 Maik Klein, Maja Kądziołka
enumflags2_derive 0.7.12
  Copyright (c) 2017 Maik Klein
equator-macro 0.4.2
  Copyright (c) 2023 sarah
filedescriptor 0.8.3
  Copyright (c) 2018 Wez Furlong
float-ord 0.3.2
  Copyright (c) 2015 The rust-float-ord Developers
font-types 0.11.3
  Copyright 2019 Colin Rothfels
  Copyright (c) 2019 Colin Rothfels
fontconfig-parser 0.5.9
  Copyright (c) 2021 Riey
fontdb 0.23.0
  Copyright (c) 2020 Yevhenii Reizner
freetype-sys 0.20.1
  Copyright (c) 2014 PistonDevelopers
futures-macro 0.3.34
  Copyright (c) 2016 Alex Crichton
  Copyright (c) 2017 The Tokio Authors
gimli 0.34.1
  Copyright (c) 2015 The Rust Project Developers
glob 0.3.4
  Copyright (c) 2014 The Rust Project Developers
gpu-allocator 0.28.0
  Copyright 2021 Traverse Research B.V.
  Copyright (c) 2021 Traverse Research B.V.
gpui-component-macros 1.1.0
  Copyright 2024 - 2026 Longbridge <https://longbridge.com>
gpui-fast-linux 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-fast-macros 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-fast-wgpu 0.1.24
  Copyright 2022 - 2025 Zed Industries, Inc.
  Copyright 2026 Longbridge.
gpui-macros 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui-pre-macros 0.3.16
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_derive_refineable 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_platform_linux 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
gpui_renderer_wgpu 0.3.0
  Copyright 2022 - 2025 Zed Industries, Inc.
hashbrown 0.14.5
  Copyright (c) 2016 Amanieu d'Antras
heck 0.5.0
  Copyright (c) 2015 The Rust Project Developers
hkdf 0.13.0
  Copyright (c) 2015-2018 Vlad Filippov
  Copyright (c) 2018-2021 RustCrypto Developers
hmac 0.13.0
  Copyright (c) 2017 Artyom Pavlov
inotify 0.11.5
  Copyright (c) Hanno Braun and contributors
inotify-sys 0.1.8
  Copyright (c) Hanno Braun and contributors
is-docker 0.2.0
  Copyright (c) 2023 Sean Larkin
is-wsl 0.4.0
  Copyright (c) 2023 Sean Larkin
jiff-static 0.2.46
  Copyright (c) 2015 Andrew Gallant
jiff-static 1.1.1
  Copyright (c) 2015 Andrew Gallant
libloading 0.8.9
  Copyright © 2015, Simonas Kazlauskas
litrs 1.1.0
  Copyright (c) 2020 Project Developers
macro_rules_attribute 0.2.3
  Copyright 2019 Daniel Henry-Mantilla <daniel.henry.mantilla@gmail.com>
  Copyright (c) 2019 Daniel Henry-Mantilla <daniel.henry.mantilla@gmail.com>
macro_rules_attribute-proc_macro 0.2.3
  Copyright 2019 Daniel Henry-Mantilla <daniel.henry.mantilla@gmail.com>
  Copyright (c) 2019 Daniel Henry-Mantilla <daniel.henry.mantilla@gmail.com>
md-5 0.11.0
  Copyright (c) 2016-2026 The RustCrypto Project Developers
  Copyright (c) 2016 Artyom Pavlov
  Copyright (c) 2009-2013 Mozilla Foundation
  Copyright (c) 2006-2009 Graydon Hoare
memoffset 0.9.1
  Copyright (c) 2017 Gilad Naaman
mime 0.3.18
  Copyright (c) 2014 Sean McArthur
mime_guess 2.0.5
  Copyright (c) 2015 Austin Bonander
mio 1.2.6
  Copyright (c) 2014 Carl Lerche and other MIO contributors
multiversion-macros 0.8.1
  Copyright 2019 Caleb Zulawski
multiversion_no_op 1.0.0
  Copyright Mozilla Foundation
naga 31.0.1
  Copyright (c) 2026 The gfx-rs developers
naga-types 31.0.1
  Copyright (c) 2026 The gfx-rs developers
noop_proc_macro 0.3.0
  Copyright (c) 2019 Luca Barbato
notify-rust 4.19.1
  Copyright (c) 2017 Hendrik Sollich
num 0.4.3
  Copyright (c) 2014 The Rust Project Developers
num-bigint-dig 0.9.1
  Copyright (c) 2014 The Rust Project Developers
num-complex 0.4.6
  Copyright (c) 2014 The Rust Project Developers
num-derive 0.4.2
  Copyright (c) 2014 The Rust Project Developers
object 0.40.0
  Copyright (c) 2015 The Gimli Developers
oo7 0.7.3
  Copyright (c) 2022 Bilal Elmoussaoui, Sophie Herold, Maximiliano Sandoval, Dhanuka Warusadura
open 5.4.5
  Copyright © `2015` `Sebastian Thiel`
ordered-float 5.5.1
  Copyright (c) 2015 Jonathan Reem
pbkdf2 0.13.0
  Copyright (c) 2017 Artyom Pavlov
  Copyright (c) 2018-2023 The RustCrypto Project Developers
phf 0.13.1
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf 0.14.0
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_generator 0.13.1
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_generator 0.14.0
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_macros 0.13.1
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_macros 0.14.0
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_shared 0.13.1
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_shared 0.14.0
  Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
presser 0.3.1
  Copyright (c) 2019 Embark Studios
proptest-macro 0.6.0
  Copyright (c) 2016 FullContact, Inc
quick-xml 0.41.0
  Copyright (c) 2016 Johann Tuffe
rangemap 1.10.0
  Copyright 2019-2022 Jeff Parsons, and [contributors](https://github.com/jeffparsons/rangemap/contributors)
  Copyright 2019 Jeffrey Parsons
read-fonts 0.37.0
  Copyright 2019 Colin Rothfels
  Copyright (c) 2019 Colin Rothfels
read-fonts 0.47.0
  Copyright 2019 Fontations Developers
  Copyright (c) 2019 Fontations Developers
renderdoc-sys 1.1.0
  Copyright (c) 2022 Eyal Kalderon
rust-embed-impl 8.14.0
  Copyright (c) 2018 pyros2097
schemars_derive 1.2.3
  Copyright (c) 2019 Graham Esau
scoped-tls 1.0.1
  Copyright (c) 2014 Alex Crichton
shellexpand 3.1.2
  Copyright (c) 2016 Vladimir Matveev
signal-hook-registry 1.4.9
  Copyright (c) 2017 tokio-jsonrpc developers
simd_helpers 0.1.1
  Copyright (c) 2019 Luca Barbato
skrifa 0.40.0
  Copyright 2019 Colin Rothfels
  Copyright (c) 2019 Colin Rothfels
skrifa 0.50.0
  Copyright 2019 Fontations Developers
  Copyright (c) 2019 Fontations Developers
socket2 0.6.7
  Copyright (c) 2014 Alex Crichton
strum_macros 0.28.0
  Copyright (c) 2019 Peter Glotfelty
swash 0.2.11
  Copyright (c) 2020 Chad Brokaw
synstructure 0.14.0
  Copyright 2016 Nika Layzell
termcolor 1.4.1
  Copyright (c) 2015 Andrew Gallant
tokio 1.55.0
  Copyright (c) Tokio Contributors
toml_datetime 1.1.3+spec-1.1.0
  Copyright Individual contributors
  Copyright (c) Individual contributors
toml_edit 0.25.22+spec-1.1.0
  Copyright Individual contributors
  Copyright (c) Individual contributors
toml_parser 1.1.7+spec-1.1.0
  Copyright Individual contributors
  Copyright (c) Individual contributors
tracing-attributes 0.1.32
  Copyright (c) 2019 Tokio Contributors
unicase 2.10.0
  Copyright (c) 2014-2026 Sean McArthur
wasm-bindgen-macro 0.2.130
  Copyright (c) 2014 Alex Crichton
wasm-bindgen-macro-support 0.2.130
  Copyright (c) 2014 Alex Crichton
wayland-backend 0.3.17
  Copyright (c) 2015 Elinor Berger
wayland-client 0.31.15
  Copyright (c) 2015 Elinor Berger
wayland-cursor 0.31.14
  Copyright (c) 2015 Elinor Berger
wayland-protocols 0.32.13
  Copyright (c) 2015 Elinor Berger
wayland-protocols-plasma 0.3.12
  Copyright (c) 2015 Elinor Berger
wayland-protocols-wlr 0.3.12
  Copyright (c) 2015 Elinor Berger
wayland-scanner 0.31.11
  Copyright (c) 2015 Elinor Berger
wayland-sys 0.31.11
  Copyright (c) 2015 Elinor Berger
wgpu 31.0.1
  Copyright (c) 2026 The gfx-rs developers
wgpu-core 31.0.1
  Copyright (c) 2026 The gfx-rs developers
wgpu-core-deps-linux-android-bsd 31.0.1
  Copyright (c) 2026 The gfx-rs developers
wgpu-hal 31.0.1
  Copyright (c) 2026 The gfx-rs developers
wgpu-naga-bridge 31.0.1
  Copyright (c) 2026 The gfx-rs developers
wgpu-sync 31.0.1
  Copyright (c) 2026 The gfx-rs developers
wgpu-types 31.0.1
  Copyright (c) 2026 The gfx-rs developers
x11rb 0.13.2
  Copyright 2019 x11rb Contributers
x11rb-protocol 0.13.2
  Copyright 2019 x11rb Contributers
xcb 1.7.1
  Copyright (c) 2013 James Miller <james@aatch.net>
  Copyright (c) 2016-2023 Rémi Thebault <@rtbo> and many others
xcursor 0.3.12
  Copyright (c) 2020 Samuele Esposito
xkbcommon 0.8.0
  Copyright (c) 2016 Remi Thebault <remi.thebault@gmail.com>
xkbcommon 0.9.0
  Copyright (c) 2016 Remi Thebault <remi.thebault@gmail.com>
xkeysym 0.2.1
  Copyright 2022-2023 John Nunley
  Copyright (c) 2022-2023 John Nunley
yazi 0.2.2
  Copyright (c) 2020 Chad Brokaw
yeslogic-fontconfig-sys 6.0.2
  Copyright 2019 YesLogic Pty. Ltd.
  Copyright 2016 Manuel Reinhardt
  Copyright 2014 Austin Bonander
  Copyright 2013 The Servo Project Developers.
yoke-derive 0.8.4
  Copyright © 2020-2024 Unicode, Inc.
zbus 5.19.2
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zbus 6.10.0
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zbus_macros 5.19.2
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zbus_macros 6.11.0
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zbus_names 4.3.5
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zbus_utils 6.2.1
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zbus_xml 5.2.1
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zcheapstr 1.4.0
  Copyright (c) 2026 Zeeshan Ali Khan & zcheapstr contributors
zed-xim 0.3.0
  Copyright (c) 2020 Riey
zeno 0.3.3
  Copyright (c) 2020 Chad Brokaw
zerocopy-derive 0.8.66
  Copyright 2023 The Fuchsia Authors
  Copyright 2019 The Fuchsia Authors.
zerofrom-derive 0.1.8
  Copyright © 2020-2024 Unicode, Inc.
zeroize_derive 1.5.0
  Copyright (c) 2019-2026 The RustCrypto Project Developers
zerovec-derive 0.11.7
  Copyright © 2020-2024 Unicode, Inc.
zgvariant 2.0.0
  Copyright (c) 2026 Zeeshan Ali Khan & zgvariant contributors
zgvariant_derive 2.0.0
  Copyright (c) 2026 Zeeshan Ali Khan & zgvariant contributors
zocket 0.2.1
  Copyright (c) 2026 Zeeshan Ali Khan & zocket contributors
zocket 0.3.0
  Copyright (c) 2026 Zeeshan Ali Khan & zocket contributors
zoter 0.3.0
  Copyright (c) 2026 Zeeshan Ali Khan & zoter contributors
zruntime 0.3.1
  Copyright (c) 2026 Zeeshan Ali Khan & zruntime contributors
  Copyright (c) 2020 Yoshua Wuyts, Stjepan Glavina & Zeeshan Ali Khan
zvariant 5.15.1
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
zvariant_derive 5.15.1
  Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
aws-lc-rs 1.20.0
  Copyright Amazon.com, Inc. or its affiliates.
aws-lc-sys 0.48.0
  Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
  Copyright (c) 2014-2024 Google Inc.
  Copyright (c) 2025-2026 Google Inc.
  Copyright (c) 1998-2011 The OpenSSL Project. All rights reserved.
  Copyright (c) 1995-1998 Eric Young (eay@cryptsoft.com). All rights reserved.
  Copyright (c) The mlkem-native project authors.
  Copyright (c) The mldsa-native project authors.
  Copyright (c) 2015-2020 the fiat-crypto authors.
  Copyright (C) 2017 - 2025, Stephan Mueller <smueller@chronox.de>.
  Copyright 2008 Google Inc.
  Copyright (c) The Go Authors. All rights reserved.
httparse 1.10.1
  Copyright (c) 2015-2025 Sean McArthur
ring 0.17.14
  Copyright (c) 2009 The Go Authors. All rights reserved.
  Copyright 2015 The Chromium Authors. All rights reserved.
  Copyright 2015-2025 Brian Smith.
rustls 0.23.49
  Copyright (c) 2016, Joseph Birr-Pixton <jpixton@gmail.com>
  Copyright (c) 2016 Joseph Birr-Pixton <jpixton@gmail.com>
rustls-pki-types 1.16.0
  Copyright 2023 Dirkjan Ochtman
  Copyright (c) 2023 Dirkjan Ochtman <dirkjan@ochtman.nl>
rustls-webpki 0.103.17
  Copyright 2015 Brian Smith.
untrusted 0.7.1
  Copyright 2015-2016 Brian Smith.
untrusted 0.9.0
  Copyright 2015-2016 Brian Smith.
ureq 3.6.0
  Copyright (c) 2019 Martin Algesten
ureq-proto 0.7.2
  Copyright 2022 Martin Algesten
windows-implement 0.60.2
  Copyright (c) Microsoft Corporation.
windows-implement 0.57.0
  Copyright (c) Microsoft Corporation.
windows-interface 0.59.3
  Copyright (c) Microsoft Corporation.
windows-interface 0.57.0
  Copyright (c) Microsoft Corporation.
openssl-probe 0.2.2
  Copyright (c) 2014 Alex Crichton
rustls-native-certs 0.8.5
  Copyright (c) 2016, Joseph Birr-Pixton <jpixton@gmail.com>
  Copyright (c) 2016 Joseph Birr-Pixton <jpixton@gmail.com>
rustls-platform-verifier 0.7.1
  Copyright (c) 2022 1Password
windows-sys 0.52.0
  Copyright (c) Microsoft Corporation.
askama 0.16.1
  Copyright 2017-2020 Dirkjan Ochtman
  Copyright (c) 2017-2020 Dirkjan Ochtman
askama_derive 0.16.1
  Copyright 2017-2020 Dirkjan Ochtman
  Copyright (c) 2017-2020 Dirkjan Ochtman
askama_macros 0.16.1
  Copyright 2017-2020 Dirkjan Ochtman
  Copyright (c) 2017-2020 Dirkjan Ochtman
askama_parser 0.16.1
  Copyright 2017-2020 Dirkjan Ochtman
  Copyright (c) 2017-2020 Dirkjan Ochtman
goblin 0.8.2
  Copyright (c) m4b 2016-2024
minimal-lexical 0.2.1
  Copyright (c) 2009 The Go Authors. All rights reserved.
nom 7.1.3
  Copyright (c) 2014-2019 Geoffroy Couprie
plain 0.2.3
  Copyright (c) 2017 Plain contributors
scroll 0.12.0
  Copyright (c) m4b 2016
scroll_derive 0.12.1
  Copyright (c) 2017
serde_spanned 1.1.3
  Copyright Individual contributors
  Copyright (c) Individual contributors
smawk 0.3.3
  Copyright (c) 2017 Martin Geisler
textwrap 0.16.4
  Copyright (c) 2016 Martin Geisler
toml 1.2.3+spec-1.1.0
  Copyright Individual contributors
  Copyright (c) Individual contributors
toml_writer 1.2.0+spec-1.1.0
  Copyright Individual contributors
  Copyright (c) Individual contributors
weedle2 5.0.0
  Copyright 2018-Present Sharad Chand
  Copyright 2022 Jan-Erik Rediger
```

## License texts

### MIT

```text
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

### Apache-2.0

```text
Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

### BSD-3-Clause

```text
BSD 3-Clause License


Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### BSD-2-Clause

```text
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the
   distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### Unicode-3.0

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE


NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0

—

Portions of ICU4X may have been adapted from ICU4C and/or ICU4J.
ICU 1.8.1 to ICU 57.1 © 1995-2016 International Business Machines Corporation and others.
```

### Zlib

```text
zlib License

(C) zune-image developers

This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
```

### BSL-1.0

```text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

### Lucide

```text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

---

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### AWS-LC

```text
AWS Libcrypto (AWS-LC)

AWS-LC is a fork of BoringSSL, which is itself a fork of OpenSSL.
Content from these and other sources retains their original licensing,
as described below. New files from AWS-LC are made available under the Apache-2.0 license OR the ISC
license. These licenses are reproduced at the bottom of this file.

```
Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
SPDX-License-Identifier: Apache-2.0 OR ISC
```


================================================================================
BoringSSL
================================================================================

BoringSSL is a Google-maintained fork of OpenSSL. Historically, code
authored by Google for BoringSSL was licensed under the ISC License.
BoringSSL has since relicensed upstream to Apache License 2.0. Existing
AWS-LC code originating from BoringSSL retains its ISC license, while
newer code taken from BoringSSL is licensed under Apache License 2.0.

```
Copyright (c) 2014-2024 Google Inc.
SPDX-License-Identifier: ISC
```

Additional individual contributions to BoringSSL-derived code are
covered under the ISC license:

  - Brian Smith (Copyright 2016)
  - Robert Nagy (Copyright 2022)
  - Arm Ltd (Copyright 2020)

```
Copyright (c) 2025-2026 Google Inc.
SPDX-License-Identifier: Apache-2.0
```

================================================================================
OpenSSL
================================================================================

Code derived from the OpenSSL project is licensed under the
Apache License, Version 2.0.

```
Copyright (c) 1998-2011 The OpenSSL Project. All rights reserved.
SPDX-License-Identifier: Apache-2.0
```

Some OpenSSL-derived files also carry the original SSLeay copyright:

```
Copyright (c) 1995-1998 Eric Young (eay@cryptsoft.com). All rights reserved.
SPDX-License-Identifier: Apache-2.0
```

Portions of OpenSSL-derived code include contributions from:

  - Sun Microsystems, Inc. (Copyright 2002)
  - Nokia (Copyright 2005)
  - Intel Corporation (Copyright 2012-2021)

These contributions are covered under the Apache-2.0 license.

================================================================================
mlkem-native
================================================================================

Code from the mlkem-native project is licensed under Apache License 2.0 or MIT or ISC.

```
Copyright (c) The mlkem-native project authors.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
mldsa-native
================================================================================

Code from the mldsa-native project is licensed under Apache License 2.0 or MIT or ISC

```
Copyright (c) The mldsa-native project authors.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
Third-Party Libraries (compiled into libcrypto/libssl)
================================================================================

Fiat Cryptography
-----------------
Synthesizing Correct-by-Construction Code for Cryptographic Primitives.
See third_party/fiat/LICENSE.

```
Copyright (c) 2015-2020 the fiat-crypto authors.
SPDX-License-Identifier: MIT
```

s2n-bignum
----------
Integer arithmetic routines for cryptography.
See third_party/s2n-bignum/s2n-bignum-imported/LICENSE.

```
Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0
```

Note: ML-KEM/SHA3 code within s2n-bignum is licensed as
Apache-2.0 OR ISC OR MIT (with attribution), sourced from the
mlkem-native project.

Jitter Entropy RNG
-------------------
CPU Jitter Random Number Generator Library.
See third_party/jitterentropy/jitterentropy-library/LICENSE.

The Jitter Entropy library is dual-licensed under a BSD-style license
and the GNU General Public License Version 2. Amazon expressly elects
to distribute the package under the 3-Clause BSD License and NOT under
GNU General Public License Version 2.

```
Copyright (C) 2017 - 2025, Stephan Mueller <smueller@chronox.de>.
SPDX-License-Identifier: BSD-3-Clause
```

Keccak / AES Reference Implementations
---------------------------------------
Public domain (CC0) contributions.
https://creativecommons.org/public-domain/cc0

Code from sources and by authors listed in comments on top of the respective files.


================================================================================
Third-Party Libraries (NOT compiled into libcrypto/libssl)
================================================================================

The following are used for testing and build tooling only. Distributing
code linked against AWS-LC (libcrypto/libssl) does NOT trigger these
license obligations.

Google Test
-----------
See third_party/googletest/LICENSE.

```
Copyright 2008 Google Inc.
SPDX-License-Identifier: BSD-3-Clause
```

Go Standard Library
-------------------
Code in ssl/test/runner/ is derived from the Go standard library.

```
Copyright (c) The Go Authors. All rights reserved.
SPDX-License-Identifier: BSD-3-Clause
```

Wycheproof Test Vectors
------------------------
Project Wycheproof is a community managed repository of test vectors that can be used by cryptography library
developers to test against known attacks, specification inconsistencies, and other various implementation bugs.

See third_party/wycheproof_testvectors/LICENSE.

```
SPDX-License-Identifier: Apache-2.0
```


================================================================================
Full License Texts
================================================================================

Apache License 2.0
------------------
Apache License
Version 2.0, January 2004
http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

    1. Definitions.

        "License" shall mean the terms and conditions for use, reproduction, and distribution as defined by Sections 1 through 9 of this document.

        "Licensor" shall mean the copyright owner or entity authorized by the copyright owner that is granting the License.

        "Legal Entity" shall mean the union of the acting entity and all other entities that control, are controlled by, or are under common control with that entity. For the purposes of this definition, "control" means (i) the power, direct or indirect, to cause the direction or management of such entity, whether by contract or otherwise, or (ii) ownership of fifty percent (50%) or more of the outstanding shares, or (iii) beneficial ownership of such entity.

        "You" (or "Your") shall mean an individual or Legal Entity exercising permissions granted by this License.

        "Source" form shall mean the preferred form for making modifications, including but not limited to software source code, documentation source, and configuration files.

        "Object" form shall mean any form resulting from mechanical transformation or translation of a Source form, including but not limited to compiled object code, generated documentation, and conversions to other media types.

        "Work" shall mean the work of authorship, whether in Source or Object form, made available under the License, as indicated by a copyright notice that is included in or attached to the work (an example is provided in the Appendix below).

        "Derivative Works" shall mean any work, whether in Source or Object form, that is based on (or derived from) the Work and for which the editorial revisions, annotations, elaborations, or other modifications represent, as a whole, an original work of authorship. For the purposes of this License, Derivative Works shall not include works that remain separable from, or merely link (or bind by name) to the interfaces of, the Work and Derivative Works thereof.

        "Contribution" shall mean any work of authorship, including the original version of the Work and any modifications or additions to that Work or Derivative Works thereof, that is intentionally submitted to Licensor for inclusion in the Work by the copyright owner or by an individual or Legal Entity authorized to submit on behalf of the copyright owner. For the purposes of this definition, "submitted" means any form of electronic, verbal, or written communication sent to the Licensor or its representatives, including but not limited to communication on electronic mailing lists, source code control systems, and issue tracking systems that are managed by, or on behalf of, the Licensor for the purpose of discussing and improving the Work, but excluding communication that is conspicuously marked or otherwise designated in writing by the copyright owner as "Not a Contribution."

        "Contributor" shall mean Licensor and any individual or Legal Entity on behalf of whom a Contribution has been received by Licensor and subsequently incorporated within the Work.
    2. Grant of Copyright License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work and such Derivative Works in Source or Object form.
    3. Grant of Patent License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable (except as stated in this section) patent license to make, have made, use, offer to sell, sell, import, and otherwise transfer the Work, where such license applies only to those patent claims licensable by such Contributor that are necessarily infringed by their Contribution(s) alone or by combination of their Contribution(s) with the Work to which such Contribution(s) was submitted. If You institute patent litigation against any entity (including a cross-claim or counterclaim in a lawsuit) alleging that the Work or a Contribution incorporated within the Work constitutes direct or contributory patent infringement, then any patent licenses granted to You under this License for that Work shall terminate as of the date such litigation is filed.
    4. Redistribution. You may reproduce and distribute copies of the Work or Derivative Works thereof in any medium, with or without modifications, and in Source or Object form, provided that You meet the following conditions:
        (a) You must give any other recipients of the Work or Derivative Works a copy of this License; and
        (b) You must cause any modified files to carry prominent notices stating that You changed the files; and
        (c) You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent, trademark, and attribution notices from the Source form of the Work, excluding those notices that do not pertain to any part of the Derivative Works; and
        (d) If the Work includes a "NOTICE" text file as part of its distribution, then any Derivative Works that You distribute must include a readable copy of the attribution notices contained within such NOTICE file, excluding those notices that do not pertain to any part of the Derivative Works, in at least one of the following places: within a NOTICE text file distributed as part of the Derivative Works; within the Source form or documentation, if provided along with the Derivative Works; or, within a display generated by the Derivative Works, if and wherever such third-party notices normally appear. The contents of the NOTICE file are for informational purposes only and do not modify the License. You may add Your own attribution notices within Derivative Works that You distribute, alongside or as an addendum to the NOTICE text from the Work, provided that such additional attribution notices cannot be construed as modifying the License.

    You may add Your own copyright statement to Your modifications and may provide additional or different license terms and conditions for use, reproduction, or distribution of Your modifications, or for any such Derivative Works as a whole, provided Your use, reproduction, and distribution of the Work otherwise complies with the conditions stated in this License.
    5. Submission of Contributions. Unless You explicitly state otherwise, any Contribution intentionally submitted for inclusion in the Work by You to the Licensor shall be under the terms and conditions of this License, without any additional terms or conditions. Notwithstanding the above, nothing herein shall supersede or modify the terms of any separate license agreement you may have executed with Licensor regarding such Contributions.
    6. Trademarks. This License does not grant permission to use the trade names, trademarks, service marks, or product names of the Licensor, except as required for reasonable and customary use in describing the origin of the Work and reproducing the content of the NOTICE file.
    7. Disclaimer of Warranty. Unless required by applicable law or agreed to in writing, Licensor provides the Work (and each Contributor provides its Contributions) on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied, including, without limitation, any warranties or conditions of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A PARTICULAR PURPOSE. You are solely responsible for determining the appropriateness of using or redistributing the Work and assume any risks associated with Your exercise of permissions under this License.
    8. Limitation of Liability. In no event and under no legal theory, whether in tort (including negligence), contract, or otherwise, unless required by applicable law (such as deliberate and grossly negligent acts) or agreed to in writing, shall any Contributor be liable to You for damages, including any direct, indirect, special, incidental, or consequential damages of any character arising as a result of this License or out of the use or inability to use the Work (including but not limited to damages for loss of goodwill, work stoppage, computer failure or malfunction, or any and all other commercial damages or losses), even if such Contributor has been advised of the possibility of such damages.
    9. Accepting Warranty or Additional Liability. While redistributing the Work or Derivative Works thereof, You may choose to offer, and charge a fee for, acceptance of support, warranty, indemnity, or other liability obligations and/or rights consistent with this License. However, in accepting such obligations, You may act only on Your own behalf and on Your sole responsibility, not on behalf of any other Contributor, and only if You agree to indemnify, defend, and hold each Contributor harmless for any liability incurred by, or claims asserted against, such Contributor by reason of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

To apply the Apache License to your work, attach the following boilerplate notice, with the fields enclosed by brackets "[]" replaced with your own identifying information. (Don't include the brackets!) The text should be enclosed in the appropriate comment syntax for the file format. We also recommend that a file or class name and description of purpose be included on the same "printed page" as the copyright notice for easier identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

ISC License
-----------
Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted, provided that the
above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.

MIT License
-----------
Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

BSD 3-Clause License
--------------------
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived
   from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

MIT No Attribution (MIT-0)
--------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

### CDLA-Permissive-2.0

```text
# Community Data License Agreement - Permissive - Version 2.0

This is the Community Data License Agreement - Permissive, Version
2.0 (the "agreement"). Data Provider(s) and Data Recipient(s) agree
as follows:

## 1. Provision of the Data

1.1. A Data Recipient may use, modify, and share the Data made
available by Data Provider(s) under this agreement if that Data
Recipient follows the terms of this agreement.

1.2. This agreement does not impose any restriction on a Data
Recipient's use, modification, or sharing of any portions of the
Data that are in the public domain or that may be used, modified,
or shared under any other legal exception or limitation.

## 2. Conditions for Sharing Data

2.1. A Data Recipient may share Data, with or without modifications, so
long as the Data Recipient makes available the text of this agreement
with the shared Data.

## 3. No Restrictions on Results

3.1. This agreement does not impose any restriction or obligations
with respect to the use, modification, or sharing of Results.

## 4. No Warranty; Limitation of Liability

4.1. All Data Recipients receive the Data subject to the following
terms:

THE DATA IS PROVIDED ON AN "AS IS" BASIS, WITHOUT REPRESENTATIONS,
WARRANTIES OR CONDITIONS OF ANY KIND, EITHER EXPRESS OR IMPLIED
INCLUDING, WITHOUT LIMITATION, ANY WARRANTIES OR CONDITIONS OF TITLE,
NON-INFRINGEMENT, MERCHANTABILITY OR FITNESS FOR A PARTICULAR PURPOSE.

NO DATA PROVIDER SHALL HAVE ANY LIABILITY FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING
WITHOUT LIMITATION LOST PROFITS), HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE DATA OR RESULTS,
EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

## 5. Definitions

5.1. "Data" means the material received by a Data Recipient under
this agreement.

5.2. "Data Provider" means any person who is the source of Data
provided under this agreement and in reliance on a Data Recipient's
agreement to its terms.

5.3. "Data Recipient" means any person who receives Data directly
or indirectly from a Data Provider and agrees to the terms of this
agreement.

5.4. "Results" means any outcome obtained by computational analysis
of Data, including for example machine learning models and models'
insights.
```

### Sparkle

```text
Copyright (c) 2006-2013 Andy Matuschak.
Copyright (c) 2009-2013 Elgato Systems GmbH.
Copyright (c) 2011-2014 Kornel Lesiński.
Copyright (c) 2015-2017 Mayur Pawashe.
Copyright (c) 2014 C.W. Betts.
Copyright (c) 2014 Petroules Corporation.
Copyright (c) 2014 Big Nerd Ranch.
All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

=================
EXTERNAL LICENSES
=================

bspatch.c and bsdiff.c, from bsdiff 4.3 <http://www.daemonology.net/bsdiff/>:

Copyright 2003-2005 Colin Percival
All rights reserved

Redistribution and use in source and binary forms, with or without
modification, are permitted providing that the following conditions 
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT,
STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING
IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.

--

sais.c and sais.h, from sais-lite (2010/08/07) <https://sites.google.com/site/yuta256/sais>:

The sais-lite copyright is as follows:

Copyright (c) 2008-2010 Yuta Mori All Rights Reserved.

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.

--

Portable C implementation of Ed25519, from https://github.com/orlp/ed25519

Copyright (c) 2015 Orson Peters <orsonpeters@gmail.com>

This software is provided 'as-is', without any express or implied warranty. In no event will the
authors be held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial
applications, and to alter it and redistribute it freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the
   original software. If you use this software in a product, an acknowledgment in the product
   documentation would be appreciated but is not required.

2. Altered source versions must be plainly marked as such, and must not be misrepresented as
   being the original software.

3. This notice may not be removed or altered from any source distribution.

--

SUSignatureVerifier.m:

Copyright (c) 2011 Mark Hamlin.

All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted providing that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT,
STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING
IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```
