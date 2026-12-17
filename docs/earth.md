# The Earth in the laboratory

Drag to rotate, pinch or use the zoom buttons, and tap a location on the visible hemisphere. With the globe focused, use the arrow keys to rotate, **+** and **−** to zoom, **Enter** to select the center and **Home** to return to the Atlantic. Pause freezes the animated wind ribbons and the ring around the selected coordinate. Reduced motion starts paused.

## Reading the image

The pin identifies a geographic point. The surface, clouds and city lights come from satellite mosaics taken in different years. Lighting is fixed relative to the viewer. The streamlines follow an illustrative field of alternating wind belts and idealized swirls. None of the artwork supplies observations or enters the forecast. A location tap supplies only latitude and longitude.

[The renderer](../src/earth.rs) traces orthographic rays to a unit sphere and samples a longitude–latitude texture with bilinear filtering. Dragging changes the camera's central meridian and latitude. For a tap at screen coordinates $x,y$ measured in globe radii from the center, positive right and up, the visible hemisphere has

$$
z = \sqrt{1 - x^2 - y^2}, \quad
\phi = \arcsin(z\sin\phi_0 + y\cos\phi_0), \quad
\lambda = \lambda_0 + \operatorname{atan2}(x, z\cos\phi_0-y\sin\phi_0).
$$

Here $\phi_0$ and $\lambda_0$ specify the center. Points outside the disk are ignored. The spherical view compresses distances near the limb. Rotate a location to the center before choosing it to reduce picking error.

Rust computes the projection once per camera change. It paints a small preview as you drag, then refines it a few rows at a time. Canvas 2D composites the cached projection, three groups of moving wind strokes and the pin. Hidden or offscreen views stop requesting animation frames. Smaller screens and low hardware concurrency reduce resolution and particle budgets. Slow frames can reduce them further.

Run `cargo test earth::` to check forward and inverse projection across the antimeridian and near the poles, pointer rejection off the disk, finite streamlines and byte-for-byte agreement between whole and incremental sphere rendering.

## Imagery and use

- NASA Earth Observatory, [The Blue Marble (2002)](https://science.nasa.gov/earth/earth-observatory/the-blue-marble-true-color-global-imagery-at-1km-resolution/). Land, shallow water and clouds by Reto Stöckli, with ocean colors and compositing by Robert Simmon. MODIS land, atmosphere and ocean teams contributed data.
- NASA Earth Observatory, [Earth at Night / Black Marble, 2016 grayscale global map](https://science.nasa.gov/earth/earth-observatory/earth-at-night/maps/). Satellite data from Suomi NPP VIIRS.
- These source images have their own [NASA media usage guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). Retain the image credits when sharing. No NASA endorsement is implied. The project's BSD license covers the original software.

## Rebuilding the texture

The [packed WebP](../web/earth.webp) contains a color-graded surface and clouds in RGB. Alpha carries an inverted light mask. The renderer restores its intensity and fades the lights in on the dark side. The texture is an artistic composite and has no radiometric calibration.

Run in an empty directory. The distributed texture was encoded with FFmpeg 7.1.6 and libwebp. Decoder rounding and encoder versions can change individual pixels.

```sh
blue=https://assets.science.nasa.gov/content/dam/science/esd/eo/content-feature/bluemarble/images
black=https://assets.science.nasa.gov/content/dam/science/esd/eo/images/imagerecords/144000/144897
curl -fsSL "$blue/land_ocean_ice_2048.jpg" -o land_ocean_ice.jpg
curl -fsSL "$blue/cloud_combined_2048.jpg" -o cloud_combined.jpg
curl -fsSL "$black/BlackMarble_2016_01deg_gray.jpg" -o lights.jpg
for f in cloud_combined land_ocean_ice lights
do
  ffmpeg -v error -i "$f.jpg" -vf scale=2048:1024:flags=lanczos -pix_fmt rgb24 -f rawvideo "$f.rgb"
done
```

Save the following as `pack.rs`.

```rust
use std::fs;
fn main() {
    let [day, sky, night] = ["land_ocean_ice", "cloud_combined", "lights"]
        .map(|name| fs::read(format!("{name}.rgb")).unwrap());
    let mut texels = Vec::new();
    let cloud =
        |x: usize, y: usize| (sky[3 * (x % 2048 + 2048 * y.min(1023))] as f32 / 255.).powf(1.13);
    for y in 0..1024 {
        for x in 0..2048 {
            let i = 3 * (x + y * 2048);
            let (r, g, b) = (day[i] as f32, day[i + 1] as f32, day[i + 2] as f32);
            let sea = ((b - r - 7.) / 22.).clamp(0., 1.);
            let land = [0.80 * r + 5., 0.84 * g + 25., 0.74 * b + 29.];
            let ocean = [3. + 0.10 * r, 30. + 0.80 * g, 48. + 0.72 * b];
            let c = cloud(x, y);
            let density = (1.16 * c).min(1.);
            let shadow = cloud(x + 2047, y.saturating_sub(1));
            let slope = (c - shadow) * 0.27;
            let lights = ((night[i] as f32 - 3.) / 124.).clamp(0., 1.).sqrt();
            for k in 0..3 {
                let base = (land[k] * (1. - sea) + ocean[k] * sea) * (1. - 0.42 * shadow);
                let cloud_top = [225., 243., 255.][k] * (1. + slope);
                texels.push((base * (1. - density) + cloud_top * density + 0.5) as u8);
            }
            texels.push(255 - (lights * (1. - 0.64 * c) * 125.) as u8);
        }
    }
    fs::write("earth.rgba", texels).unwrap();
}
```

```sh
rustc --edition 2021 -O pack.rs
./pack
ffmpeg -v error -f rawvideo -pix_fmt rgba -s 2048x1024 -i earth.rgba \
  -c:v libwebp -quality 79 -compression_level 5 earth.webp
sha256sum cloud_combined.jpg land_ocean_ice.jpg lights.jpg earth.webp
```

Reference SHA-256 hashes

```text
daddaad84d7a33bbbc86cdda3f591099f57cee8607b7bcf3b67eb7e4f7a1c793  cloud_combined.jpg
d4dc80a6ef571939d0abe04a9bed3d3d1e6cd63e59514be1c5e43a6b069e6f1e  land_ocean_ice.jpg
4d2158f59123dadf0696a1cf8909c45018a1de8d0daab40da04122a5aa7f27c6  lights.jpg
6604eec5d226819cfbb4428720f4305eb084662a17d1d131b7f83f4d052723fc  earth.webp
```
