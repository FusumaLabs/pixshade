# pixshade-cli

The `pixshade` command line. Not published to crates.io yet: `cargo install --path crates/pixshade-cli`.

```sh
pixshade list -f legend -k gen          # the catalogue, filtered (also --ids, --json, --presets)
pixshade render "neon_city|noir_film" -o city.png -s 1280x720 -t 4
pixshade sheet -c 3 -s 320x180 jedi_battle blade_city moebius_desert   # a contact sheet
pixshade frames ghibli_valley -n 120 --fps 30 -o frames/              # a PNG sequence
pixshade bench "neon_grid|crt" jedi_battle -s 640x360                  # CPU against GPU
pixshade radiance scene.png --bilinear -o lit.png --bench 10          # light a painted scene
pixshade gpu                                                           # which of these run on the GPU
pixshade agsl translate shader.agsl                                    # runs agsl2rs
```

Chains are a generator and then post effects joined by `|`. Pictures are PNG, or PPM when the name ends in `.ppm`.
Renders use the GPU when there is a real adapter and the CPU otherwise (`--cpu` forces the CPU, at any size;
`PIXSHADE_GPU=0` pretends there is no adapter). The palette is the family's own unless `-p` names one
(`pixshade palettes`).

`radiance` takes a painted PNG: black pixels are walls, a pixel with a channel at 200 or more is a light of that colour,
the rest is open space. Without a file it lights a built-in room.
