<h1 align="center">Reallusion Headshot Plug In - Photo to Rigged Head Generator for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ffa500?style=flat&labelColor=555" alt="Version v1.0"></p>
​
<p align="center"><i>Reallusion Headshot Plug In - headshot generator, Character Creator plugin, photo to 3D head, facial rigging, digital human</i></p>

<p align="center"><img src="./assets/cover.png" alt="Reallusion Headshot Plug In on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Windows Install Guide</h2>

<p align="center">
  <a href="https://camilak908.github.io/reallusion-headshot-plug-in/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added batch headshot processing so multiple photos can be queued and converted to rigged heads in a single pass from the Headshot panel.
* Fixed texture seam artifacts around the ears and neck that appeared on EXR and 16-bit TIFF source images.
* Improved jaw and lip weighting on generated morph sliders, reducing cleanup needed in the Expression Editor.
* Updated the bundled face landmark model to v4.2 for better results on profile and three-quarter angle photos.
* Removed the legacy 1024 px texture cap; heads now generate with 2048 px diffuse maps by default.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Batch queue, 2048 px textures, landmark model v4.2 |
| 2026.1 | 2026-01-07 | Profile angle support, ear seam fix, faster solve |
| 2025.4 | 2025-11-12 | Morph slider export, EXR input, UI panel redesign |
| 2025.3 | 2025-09-24 | Texture transfer fix, glTF export, memory reduction |
| 2025.2 | 2025-08-05 | Beard and hair mask tools, 30 percent faster solve |
​
## Core features

* Generates a rigged digital human head from a single photo inside Character Creator.
* Fits head geometry and skin texture to the source image using landmark detection.
* Produces a full set of facial morph sliders aligned to the CC expression profile.
* Supports JPG, PNG, TIFF and EXR input for photo and render sources.
* Exports heads to FBX and glTF with armature and morph targets intact.
* Includes manual alignment controls for eye line, jaw edge and head scale.
* Preview renders update in the Headshot panel before committing the result to the project.
* Runs on Windows 10 and Windows 11 with a local, offline solve.

## Migration from previous versions

Version 2026.2 moves headshot presets out of the shared Character Creator user folder and into a dedicated `Headshot` directory under Documents. Existing presets are not read from the old location, and the 1024 px texture cap is gone, so projects saved with the old cap will regenerate maps at 2048 px and increase project size. The legacy `Headshot_legacy.morph` sliders are no longer written to new heads.
​
The upgrade path is to export your saved presets as `.hsp` files from the old panel before updating, then reimport them with the preset manager after launch. Back up your project `.ccProject` files to a separate drive first. After the update, re-run generation on any open heads so the new landmark model and texture size take effect.

## FAQ

### Can I generate a head from a photo taken at an angle?

Yes. The bundled landmark model handles frontal, three-quarter and profile photos, though a well lit frontal shot still gives the cleanest alignment.

### Do generated heads carry over to iClone without extra steps?

Yes. The head is added as a standard CC character asset, so it loads in iClone with the same morph sliders and armature assigned.

### Can I adjust the result after generation?

Yes. Use the manual alignment controls in the Headshot panel, or edit the generated morph sliders and weights in the Character Creator Expression Editor.

### Does the plugin need an internet connection to process a photo?

No. Landmark detection, texture fitting and rigging all run locally, so photos never leave the machine.

## Notes

Headshot Plug In and Character Creator are trademarks of Reallusion Inc. Windows is a trademark of Microsoft Corporation. Other product names mentioned are the property of their respective owners.

<!-- m:2068ec4ad4 -->
