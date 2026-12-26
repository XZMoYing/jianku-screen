Jianku Screen Next uses the library sources from CapSoftware/cpal at 6013cb5f8bd34ddfbf7b215b9540fd211ce829fc under Apache-2.0 (see LICENSE). Top-level examples and their Cargo targets are omitted.

The Windows shared-mode input and output paths in src/host/wasapi/device.rs retain the original endpoint mix descriptor when the sample type, channel count, sample rate and byte stride match. This preserves speaker masks and valid sample bits for loopback capture, microphones and silent playback. Other requests still require exact format support.

Enumeration retains the endpoint’s validated native format even if the reconstructed descriptor fails the driver check. The vendored source also makes a guard lifetime explicit and removes trailing whitespace.
