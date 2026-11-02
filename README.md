A Doom port based on [Room](./room/README.md).

Phase 4:
- then work with mouselook too
- Isochronous playback thread
? Try Hexen WAD.

---

## Unsafe removal

Possible follow-ups:
+ Profile that speed-up.
- Turn menu page pointers into indexes.
- Use slices in SHA1/checksum.
- Load the status bar and intermission graphics through typed handles instead of the unsafe callback tables.
- Move the renderer's texture, flat and colormap tables into owned Vecs. That would free G_InitNew/G_DoLoadLevel.
- Make sound channels a Vec.
- Make the demo buffers a Vec with explicit overflow emulation.
- Replace the module-level lint allows with commented blocks one module at a time.
- Look at R_MapPlane and finecosine in plane.rs: they're safe functions whose docs still describe real-sounding preconditions. That's a possible soundness gap.
