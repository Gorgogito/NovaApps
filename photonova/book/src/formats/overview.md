# Format overview

External bytes enter PhotoNova through four main paths:

- `photonova-psd` parses and writes PSD and PSB structures.
- `photonova-codecs` decodes and encodes flat raster formats.
- `photonova-format` loads and saves the native `.pnova` bundle.
- `photonova-affinity` reads native Affinity documents (`.af`, `.afdesign`, `.afphoto`, `.afpub`): layers, artboards, vectors, text, images and masks; it does not write them.

`photonova-io` maps PSD and flat images into the document model and exports documents back to those formats. It is the integration layer; parsing limits remain the responsibility of the underlying format crates.

Formats are a primary security boundary. File extension is not a trust signal, metadata can be attacker-controlled, and small compressed inputs can declare very large decoded outputs. Callers should use the bounded default APIs and preserve errors rather than retrying with unlimited limits.

See [PSD and PSB](psd-psb.md), [Raster formats](raster-formats.md), [SVG](svg.md), [Affinity documents](affinity.md), and [The `.pnova` format](pnova.md). Cross-format hardening guidance is in [Parser hardening](../security/parser-hardening.md).
