/* The little of the browser's WebGPU types this page names; the repository
 * has no WebGPU type package. */
export interface GPUTexture { readonly width: number; readonly height: number; readonly sampleCount: number }
export type GPUDevice = EventTarget;
export type GPUErrorEvent = Event & { readonly error: { readonly message: string } };
