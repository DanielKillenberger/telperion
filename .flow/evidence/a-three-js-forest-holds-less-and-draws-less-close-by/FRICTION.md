# Friction

- **25 Dec 2026, a real WebGPU page in headless Chromium.** The first WebGPU page after the browser starts sometimes gets no adapter ("A valid external Instance reference no longer exists") and three.js silently draws with WebGL2 instead; loading the page again gets one. A screenshot of a real WebGPU canvas is blank, so the picture has to be read from the canvas. About 5 minutes. A shared helper that loads the page until `renderer.backend.device` is there, and reads the canvas, would remove it.
- **25 Dec 2026, timing beside other jobs.** Pictures taken with a share of the card also printed times, and one of them read 54.6 ms where the card alone gives 33. About 5 minutes to time it again. Only a `--card` run's times are used.
