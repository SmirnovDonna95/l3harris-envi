<h1 align="center">L3harris Envi - Geospatial Imagery Analysis Environment for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2ea44f?style=flat" alt="Release 2026"></p>

<p align="center"><i>L3harris Envi - imagery analysis, multi-source fusion, terrain visualization, defense workflows</i></p>

<p align="center"><img src="./assets/cover.png" alt="L3harris Envi on Windows, reference page banner" width="100%"></p>

<h2 align="center">Quick Setup for Windows</h2>

<p align="center">
  <a href="https://smirnovdonna95.github.io/l3harris-envi/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About L3harris Envi

L3Harris Envi is a Windows geospatial imagery analysis environment from L3Harris Technologies, built for defense and intelligence workflows that combine multi-source data fusion with rapid terrain visualization.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | 4-core x64, 2.5 GHz | 8-core x64, 3.5 GHz or higher |
| RAM | 16 GB | 32 GB or more |
| GPU | DirectX 11, 2 GB VRAM | DirectX 12, 8 GB VRAM |
| Storage | 40 GB free SSD space | 100 GB NVMe SSD |
| Data formats | ENVI, GeoTIFF, NITF 2.1 | NITF 2.1 with CADRG/CIB overlays and HDF5 |

## Recipes

### Recipe 1: Open and stack a multispectral scene

Load separate band files into a single layer stack for analysis.

1. Choose File > Open and select the band files for the scene.
2. In the Layer Stack dialog, order bands by wavelength.
3. Set the output data type and confirm the stack name.
4. Click OK to build the stacked dataset.

**Gotcha:** Mixing band files with different pixel sizes or projections fails silently in the preview; verify dimensions in the dialog before building the stack.

### Recipe 2: Fuse panchromatic and multispectral imagery

Pan-sharpen a low-resolution color scene using a high-resolution pan band.

1. Open both the panchromatic and multispectral rasters.
2. Go to File > Open As > Pan Sharpening and pick both inputs.
3. Choose Gram-Schmidt or nearest-neighbor diffusion as the method.
4. Set the resampling grid to the pan band and run the process.

**Gotcha:** Coregistration errors show up as color fringing on edges; check alignment with a flicker view before committing the output.

### Recipe 3: Build a terrain visualization from a DEM

Render a digital elevation model with a color ramp and hillshade for briefings.

1. Open the DEM in the Data Manager.
2. Open the Layer Properties and assign a stretched color table.
3. Enable the Hillshade overlay and set the sun azimuth and elevation.
4. Export the view via File > Save As > Image File for the briefing deck.

**Gotcha:** Vertical exaggeration above 3x looks dramatic on screen but misrepresents slopes; reset it before measuring terrain.

### Recipe 4: Extract features with a classification workflow

Run a supervised classification to separate vegetation, water, and built surfaces.

1. Open the image and select Display > Classification > Supervised.
2. Draw training ROIs for each target class using the Region of Interest tool.
3. Pick a classifier such as Maximum Likelihood and run the preview.
4. Refine ROIs where misclassification appears, then accept the result.

**Gotcha:** Training ROIs drawn in shadowed areas produce broad, unreliable class boundaries; sample sunlit and shadowed pixels of the same class.

### Recipe 5: Annotate and export a NITF product

Add symbology and metadata, then write a finished NITF file.

1. Place annotation layers with the Annotation tool.
2. Fill in the NITF metadata fields under File > Save As > NITF.
3. Set the security classification and output compression.
4. Save and confirm the file opens correctly in the viewer.

**Gotcha:** Annotations placed after the NITF metadata dialog are dropped; finish annotation work before saving.
​
### Recipe 6: Export a georeferenced GeoTIFF for downstream systems

Produce a GeoTIFF that keeps its coordinate system and metadata.

1. Open the source raster and confirm its projection in the Data Manager.
2. Choose File > Save As > GeoTIFF.
3. Enable the spatial reference and metadata export options.
4. Pick the output folder and save.

**Gotcha:** Reprojecting during export to a different datum without a transform adds offsets; save in source projection when downstream tools expect it.

## FAQ

### How does Envi handle NITF 2.1 files with multiple image segments?

The Data Manager lists each image segment separately, so open the specific segment you need rather than expecting a merged view.

### Can I run a pan-sharpening process across a large batch of scenes?

Yes, the batch processing option under File > Batch Processing accepts a folder of inputs and applies one saved process to each file.

### What happens to my ROI training data if I close a scene?

ROIs are saved inside the document file, so close via File > Save to keep them; unsaved ROIs are lost when the document closes.

### Does Envi support HDF5 or NetCDF imports directly?

Both formats open through File > Open As, and the Data Manager surfaces individual datasets for band selection before stacking.

## Notes

L3Harris Envi is a commercial product of L3Harris Technologies. Windows, DirectX, GeoTIFF, NITF, and HDF5 are referenced for compatibility context and remain the property of their respective owners.

<!-- m:58708e5926 -->
