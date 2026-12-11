# Pixel Diff

Two PNGs in. One offline HTML report out, with a before/after slider and a pixel overlay.

```sh
cargo run --release -- before.png after.png -o review.html
```

The PNGs must have the same dimensions.

![A shifted button highlighted by Pixel Diff](demo.png)
