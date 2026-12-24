import { invokeCommandOrThrow } from '../../lib/ipc'
import type {
  CollectionSummary,
  FilterFacets,
  FolderDeleteSummary,
  FolderSummary,
  GalleryImage,
  GalleryPage,
  GalleryQuery,
  ImageDetails,
  TagListEntry,
  UpdateImageDetailsInput
} from './types'

export const PAGE_SIZE = 60

export function listCollections(): Promise<CollectionSummary[]> {
  return invokeCommandOrThrow<CollectionSummary[]>('list_collections')
}

export function createCollection(name: string): Promise<CollectionSummary> {
  return invokeCommandOrThrow<CollectionSummary>('create_collection', { name })
}

export function renameCollection(collectionId: string, name: string): Promise<CollectionSummary> {
  return invokeCommandOrThrow<CollectionSummary>('rename_collection', { collectionId, name })
}

export function moveCollection(
  collectionId: string,
  direction: -1 | 1
): Promise<CollectionSummary[]> {
  return invokeCommandOrThrow<CollectionSummary[]>('move_collection', { collectionId, direction })
}

export function deleteCollection(collectionId: string): Promise<null> {
  return invokeCommandOrThrow<null>('delete_collection', { collectionId })
}

export function listFolders(collectionId: string): Promise<FolderSummary[]> {
  return invokeCommandOrThrow<FolderSummary[]>('list_folders', { collectionId })
}

export function createFolder(
  collectionId: string,
  parentId: string | null,
  name: string
): Promise<FolderSummary> {
  return invokeCommandOrThrow<FolderSummary>('create_folder', { collectionId, parentId, name })
}

export function renameFolder(folderId: string, name: string): Promise<FolderSummary> {
  return invokeCommandOrThrow<FolderSummary>('rename_folder', { folderId, name })
}

export function moveFolder(folderId: string, parentId: string | null): Promise<FolderSummary> {
  return invokeCommandOrThrow<FolderSummary>('move_folder', { folderId, parentId })
}

export function deleteFolder(folderId: string): Promise<FolderDeleteSummary> {
  return invokeCommandOrThrow<FolderDeleteSummary>('delete_folder', { folderId })
}

export function listLibraryImages(query: GalleryQuery): Promise<GalleryPage> {
  return invokeCommandOrThrow<GalleryPage>('list_library_images', { query })
}

export function setImageFavorite(imageId: string, favorite: boolean): Promise<GalleryImage> {
  return invokeCommandOrThrow<GalleryImage>('set_image_favorite', { imageId, favorite })
}

export function moveImage(
  imageId: string,
  collectionId: string,
  folderId: string | null
): Promise<GalleryImage> {
  return invokeCommandOrThrow<GalleryImage>('move_image', { imageId, collectionId, folderId })
}

export function getImageDetails(imageId: string): Promise<ImageDetails> {
  return invokeCommandOrThrow<ImageDetails>('get_image_details', { imageId })
}

export function updateImageDetails(
  imageId: string,
  input: UpdateImageDetailsInput
): Promise<ImageDetails> {
  return invokeCommandOrThrow<ImageDetails>('update_image_details', { imageId, input })
}

export function deleteImage(imageId: string): Promise<null> {
  return invokeCommandOrThrow<null>('delete_image', { imageId })
}

export function exportImage(imageId: string, destination: string): Promise<string> {
  return invokeCommandOrThrow<string>('export_image', { imageId, destination })
}

export function getFilterFacets(): Promise<FilterFacets> {
  return invokeCommandOrThrow<FilterFacets>('get_filter_facets')
}

export function listTags(): Promise<TagListEntry[]> {
  return invokeCommandOrThrow<TagListEntry[]>('list_tags')
}

export function createTag(name: string): Promise<TagListEntry> {
  return invokeCommandOrThrow<TagListEntry>('create_tag', { name })
}

export function renameTag(tagId: string, name: string): Promise<TagListEntry> {
  return invokeCommandOrThrow<TagListEntry>('rename_tag', { tagId, name })
}

export function deleteTag(tagId: string): Promise<null> {
  return invokeCommandOrThrow<null>('delete_tag', { tagId })
}
