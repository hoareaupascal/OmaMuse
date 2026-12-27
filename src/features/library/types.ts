export interface CollectionSummary {
  id: string
  name: string
  description: string | null
  sortOrder: number
  imageCount: number
  createdAt: string
  updatedAt: string
}

export interface FolderSummary {
  id: string
  collectionId: string
  parentId: string | null
  name: string
  sortOrder: number
  imageCount: number
  createdAt: string
  updatedAt: string
}

export interface FolderDeleteSummary {
  movedImages: number
  reparentedFolders: number
}

export type Tone = 'dark' | 'light' | 'mixed' | 'unknown'

export type GalleryCardKind = 'image' | 'set'

export interface GalleryImage {
  kind: GalleryCardKind
  id: string
  coverImageId: string
  imageCount: number
  collectionId: string
  folderId: string | null
  filename: string
  title: string | null
  width: number
  height: number
  aspectRatio: number
  isFavorite: boolean
  tone: Tone
  dominantColor: string | null
  createdAt: string
  updatedAt: string
}

export interface GalleryPage {
  items: GalleryImage[]
  total: number
  offset: number
  limit: number
}

export type GalleryScope = 'all' | 'favorites' | 'collection' | 'folder'

export type GallerySort = 'recent' | 'modified' | 'filename' | 'dimensions' | 'size'

export interface GalleryFilters {
  search: string | null
  format: string | null
  tone: string | null
  dominantColor: string | null
  visualTheme: string | null
  designScheme: string | null
  minLongEdge: number | null
  tagId: string | null
}

export interface LibraryFilterState {
  format: string | null
  tone: string | null
  dominantColor: string | null
  visualTheme: string | null
  designScheme: string | null
  minLongEdge: number | null
  tagId: string | null
}

export const EMPTY_LIBRARY_FILTERS: LibraryFilterState = {
  format: null,
  tone: null,
  dominantColor: null,
  visualTheme: null,
  designScheme: null,
  minLongEdge: null,
  tagId: null
}

export interface GalleryQuery {
  scope: GalleryScope
  collectionId: string | null
  folderId: string | null
  filters: GalleryFilters
  sort: GallerySort
  offset: number
  limit: number
}

export interface TagListEntry {
  id: string
  name: string
  imageCount: number
}

export interface FilterFacets {
  formats: string[]
  tones: string[]
  dominantColors: string[]
  visualThemes: string[]
  designSchemes: string[]
}

export interface TagSummary {
  id: string
  name: string
}

export interface ImageDetails {
  id: string
  collectionId: string
  collectionName: string
  folderId: string | null
  folderName: string | null
  filename: string
  title: string | null
  description: string | null
  storageKey: string
  mimeType: string
  format: string
  fileSize: number
  width: number
  height: number
  aspectRatio: number
  isFavorite: boolean
  tone: Tone
  dominantColor: string | null
  visualTheme: string | null
  designScheme: string | null
  exifJson: string | null
  tags: TagSummary[]
  palette: string[]
  createdAt: string
  updatedAt: string
}

export interface UpdateImageDetailsInput {
  title: string | null
  description: string | null
  visualTheme: string | null
  designScheme: string | null
  tags: string[]
}

export interface ImageSetDetails {
  id: string
  collectionId: string
  collectionName: string
  folderId: string | null
  folderName: string | null
  title: string | null
  description: string | null
  visualTheme: string | null
  designScheme: string | null
  isFavorite: boolean
  coverImageId: string
  tags: TagSummary[]
  images: ImageDetails[]
  createdAt: string
  updatedAt: string
}

export interface UpdateImageSetInput {
  title: string | null
  description: string | null
  visualTheme: string | null
  designScheme: string | null
  tags: string[]
}
