export type ImportItemStatus = 'imported' | 'duplicate' | 'failed'

export interface ImportItemResult {
  sourcePath: string
  filename: string
  status: ImportItemStatus
  imageId: string | null
  existingImageId: string | null
  message: string | null
}

export interface ImportReport {
  total: number
  imported: number
  duplicatesSkipped: number
  failed: number
  setId?: string | null
  items: ImportItemResult[]
}
