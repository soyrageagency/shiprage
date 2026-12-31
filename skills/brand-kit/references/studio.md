# The studio: product scenes from code

`${CLAUDE_PLUGIN_ROOT}/studio` holds a small photography studio for Blender. The logo geometry
that draws the SVG also builds the sign, the packaging and the wall behind it, so the pieces
match by construction.

If that is not a real path here, the plugin folder is three levels above this file.

Needs Blender 4.2 or newer and Python 3.10+ (`fontTools` only for `draw.outline`). Ask before
installing anything. If the user does not want Blender, skip the scenes.

| File | Does |
|---|---|
| `draw.py` | Strands, rounded wires, halftones, letters as outlines; writes `art/*.svg` |
| `shiprage raster art -f fonts -w 2400` | Turns the artwork into textures |
| `kit3d.py` | Slabs, bottles, ribbons, tubes, signs, lamps, backdrops, light, camera |
| `render.py file.py:scene` | Renders one or several scenes, previews at 1000 px by default |

Start from `examples/letter-tile/` in that folder: 40 lines, one letter icon.

## Working order

1. Preview at 1000 px and 48 samples. It takes seconds on a GPU. Look at the image.
2. Correct composition first, then light, then material.
3. Final at 2880 px and 160 to 200 samples, two scenes at a time.

## Sets that belong to the brand

- Build the set from the device: Onda's wall is her tile pattern, grapa's app icons are joined by real staples.
- One saturated colour for the whole background beats a neutral studio.
- One hero per scene, large enough to touch or leave the frame. Props only if the trade uses them.
- Vary the camera across the set: one frontal, one from above, one low and close, one flat lay.

## Light and material

- `sun()` with `softness` near 1 gives the crisp graphic shadow of current product photography.
  Add one large `softbox()` for the highlight.
- Colours washed out: lower `scene["exposure"]` by 0.2 before touching the lights.
- Steel looks grey and flat under plain light. Use `studio()`, whose strips give it reflections.
- Lamps burn to white above a strength of 2. Keep `glow()` low when the hue matters.
- `film=420` on a pale, glossy material gives pearl.

## Common faults

| You see | Cause |
|---|---|
| Text mirrored on a wing or lid | That face is unwrapped from below: flip the artwork |
| Artwork stretched on the sides of a volume | Give top and side faces their own artwork |
| A curved edge cutting through an object | The backdrop bends too early: raise `y` in `cove()` |
| Logo in the wrong font | The texture was made without the font file: use outlines or `-f` |
