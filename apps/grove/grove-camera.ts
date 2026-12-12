import type { CameraPose, Vec3 } from "@telperion/render/camera";

export type CameraPresetId = "establishing" | "wide" | "hero";
export type ForestScale = 8 | 64 | 256 | 1024;
export const FOREST_SCALES: readonly ForestScale[] = [8, 64, 256, 1024];

export interface CameraPreset {
  readonly label: string;
  readonly pose: CameraPose;
}

export const CAMERA_PRESETS: Record<CameraPresetId, CameraPreset> = {
  establishing: {
    label: "Establishing",
    pose: { position: [3.0, 5.5, 42.0], target: [-2.0, 9.0, -35.0] },
  },
  wide: {
    label: "Wide All 8",
    pose: { position: [48.0, 34.0, 68.0], target: [-4.0, 8.0, -40.0] },
  },
  hero: {
    label: "Hero Close-up",
    pose: { position: [-1.5, 4.5, 24.5], target: [-9.0, 6.8, 10.0] },
  },
};

/** Returns extent-scaled Establishing, Wide, and Hero Close-up camera presets. */
export function cameraPresetsForScale(
  scale: ForestScale,
  halfExtent: number,
  heroFocus: Vec3 = [-9.0, 0.0, 10.0],
): Record<CameraPresetId, CameraPreset> {
  if (scale === 8) return CAMERA_PRESETS;
  const h = Math.max(halfExtent, 40);
  return {
    establishing: {
      label: "Establishing",
      pose: {
        position: [heroFocus[0] + 10.0, 11.5, h + 30.0],
        target: [0.0, 10.0, -h * 0.45],
      },
    },
    wide: {
      label: `Wide All ${scale}`,
      pose: {
        position: [h * 0.9 + 36.0, Math.max(48.0, h * 0.55), h * 1.15 + 48.0],
        target: [0.0, 10.0, -h * 0.05],
      },
    },
    hero: {
      label: "Hero Close-up",
      pose: {
        position: [heroFocus[0] + 8.5, 5.2, heroFocus[2] + 16.5],
        target: [heroFocus[0], 7.0, heroFocus[2]],
      },
    },
  };
}
