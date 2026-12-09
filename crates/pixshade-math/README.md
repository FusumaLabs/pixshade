# pixshade-math

Tiny GLSL-flavoured maths for pixels: `Vec2`, `Vec3`, colours from bytes, hashes, value noise, easing. No dependencies.

It is the vocabulary the [pixshade](https://github.com/FusumaLabs/pixshade) crates share, so a colour from one is a colour
in the other. You rarely add it yourself: `pixshade` re-exports it as `pixshade::math`, `pixshade-radiance` re-exports
`Vec3` and `vec3`.

```rust
use pixshade_math::{vec3, Vec3};

let warm: Vec3 = vec3(1.0, 0.8, 0.4) * 2.0;
assert!(warm.luma() > 1.0);
```

## License

MIT
