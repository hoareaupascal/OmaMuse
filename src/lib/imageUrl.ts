export type ImageVariant = 'thumb' | 'preview' | 'original'

/** Local managed image URL served by the Rust `omamuse://` protocol. */
export function imageUrl(imageId: string, variant: ImageVariant = 'thumb'): string {
  return `omamuse://localhost/${variant}/${encodeURIComponent(imageId)}`
}
