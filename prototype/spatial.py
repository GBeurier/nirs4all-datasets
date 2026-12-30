"""Render reduced, non-quantitative display planes beside verified hyperspectral sources."""

from __future__ import annotations

import base64
import io

import numpy as np


def spatial_preview(cube: np.ndarray, axis: np.ndarray, *, shape: tuple[int, int, int], origin: tuple[int, int] = (0, 0), mask: np.ndarray | None = None) -> dict:
    """Extract nine bands and a false-color composite without returning raw pixel values."""
    from PIL import Image

    if cube.ndim != 3 or shape[-1] < 3 or axis.shape != (shape[-1],) or cube.shape[-1] != shape[-1] or not np.isfinite(axis).all():
        raise ValueError("Incompatible band grid")
    if any(start < 0 or start + size > limit for start, size, limit in zip(origin, cube.shape[:2], shape[:2], strict=True)):
        raise ValueError("Invalid spatial window")
    height, width, bands = cube.shape
    scale = min(1, 200 / max(height, width))
    y, x, selected = np.ix_(
        np.linspace(0, height - 1, max(1, round(height * scale))).round().astype(int),
        np.linspace(0, width - 1, max(1, round(width * scale))).round().astype(int),
        np.linspace(0, bands - 1, min(9, bands)).round().astype(int),
    )
    pixels = cube[y, x, selected].astype(float)
    if mask is not None:
        if mask.shape == cube.shape:
            valid = mask[y, x, selected]
        elif mask.shape == cube.shape[:2]:
            valid = mask[y[:, :, 0], x[:, :, 0]]
        else:
            raise ValueError("Mismatched scene mask")
        pixels[~valid.astype(bool)] = np.nan

    def encode(values: np.ndarray) -> str:
        stream = io.BytesIO()
        Image.fromarray(values).save(stream, format="PNG")
        return base64.b64encode(stream.getvalue()).decode("ascii")

    finite = np.isfinite(pixels)
    pixels[~finite] = np.nan
    low, high = np.nanpercentile(pixels, [2, 98], axis=(0, 1))
    if not np.isfinite([low, high]).all():
        raise ValueError("Empty display plane")
    span = np.where(high > low, high - low, 1)
    values = np.rint(255 * np.clip(np.nan_to_num((pixels - low) / span), 0, 1)).astype("uint8")
    rgb = [len(low) - 2, len(low) // 2, 1] if len(low) >= 5 else [len(low) - 1, len(low) // 2, 0]
    alpha = finite.astype("uint8") * 255
    return {
        "shape": shape,
        "window": [*origin, height, width],
        "axis": axis[selected.ravel()].tolist(),
        "indices": selected.ravel().tolist(),
        "rgb": rgb,
        "planes": [encode(np.stack([values[..., i], alpha[..., i]], axis=-1)) for i in range(len(low))],
        "composite": encode(np.dstack((values[..., rgb], alpha[..., rgb].min(axis=-1)))),
    }
