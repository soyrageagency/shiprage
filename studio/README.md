# Studio

A small product-photography studio for Blender, driven by the same geometry that draws the
logo. The [`brand-kit`](../skills/brand-kit/SKILL.md) skill uses it for its scenes; you can also
run it by hand.

![A rope bent into an S on an enamel tile](examples/letter-tile/tile.jpg)

```bash
cd studio
python examples/letter-tile/art.py                       # draws art/*.svg
shiprage raster examples/letter-tile/art                 # SVG to PNG textures
python render.py examples/letter-tile/scenes.py:tile     # 1000 px preview
python render.py examples/letter-tile/scenes.py:tile --width 2880 --samples 200
```

Needs [Blender](https://www.blender.org) 4.2 or newer and Python 3.10+. Set `BLENDER` to the
executable if it is not found. `draw.outline()` also needs `fonttools`.

| File | |
|---|---|
| `draw.py` | Strands, wires, halftones, letters as outlines, SVG sheets |
| `kit3d.py` | Materials, objects, sets, light and camera. Every function has a one-line description |
| `render.py` | Finds Blender and renders several scenes in parallel |

Colours stay close to their hex values because scenes render with the Khronos PBR Neutral
transform instead of a filmic curve.
