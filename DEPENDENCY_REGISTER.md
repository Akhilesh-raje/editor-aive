# Dependencies AIVE changes or adds (upstream's own are listed in ATTRIBUTION.md and Cargo.lock)

| Dependency | Version | Licence | Checked | Use |
|---|---|---|---|---|
| ureq (copied to `aive/ureq/`) | 3.5.0 | MIT OR Apache-2.0 | `LICENSE-MIT` (Copyright (c) 2019 Martin Algesten) and `LICENSE-APACHE` read in the copy, 2026-12-09; both kept | patch 002: refuses non-loopback addresses |
| Lucide icons, `lucide-static` (SVG files copied to `crates/ui-egui/icons/lucide/`) | 1.89.0 (npm tarball sha256 48d3567cd108d28ce6ac71d088d68e5e9aa672eb46443d66c62d736db620b606) | ISC; icons derived from Feather: MIT | `LICENSE` read in the package 2026-12-10 (Copyright (c) 2026 Lucide Icons and Contributors; Feather part Copyright (c) 2013-present Cole Bemis); kept as `crates/ui-egui/icons/lucide/LICENSE` | icons on the tabs shown by default (founder decision #6, 2026-12-10); to be replaced by AIVE-drawn icons over time |
