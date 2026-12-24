import type { ReactNode } from 'react'
import {
  ChevronDownIcon,
  ChevronRightIcon,
  CollectionIcon,
  FolderIcon,
  HeartIcon,
  LibraryIcon,
  MoreIcon,
  PlusIcon,
  TagIcon
} from '../../components/Icons'
import type { CollectionSummary, FolderSummary, TagListEntry } from './types'

interface ExplorerSidebarProps {
  page: 'library' | 'favorites' | 'settings'
  collections: CollectionSummary[]
  foldersByCollection: Record<string, FolderSummary[] | undefined>
  expandedCollections: Set<string>
  expandedFolders: Set<string>
  selectedCollectionId: string | null
  selectedFolderId: string | null
  loading: boolean
  error: string | null
  onSelectAll: () => void
  onSelectFavorites: () => void
  onSelectCollection: (collectionId: string) => void
  onSelectFolder: (collectionId: string, folderId: string) => void
  onToggleCollection: (collectionId: string) => void
  onToggleFolder: (folderId: string) => void
  onCreateCollection: () => void
  onCollectionMenu: (collection: CollectionSummary, x: number, y: number) => void
  onFolderMenu: (collectionId: string, folder: FolderSummary, x: number, y: number) => void
  tags: TagListEntry[]
  activeTagId: string | null
  activeFilterCount: number
  onSelectTag: (tagId: string) => void
  onCreateTag: () => void
  onTagMenu: (tag: TagListEntry, x: number, y: number) => void
  onClearFilters: () => void
}

export function ExplorerSidebar({
  page,
  collections,
  foldersByCollection,
  expandedCollections,
  expandedFolders,
  selectedCollectionId,
  selectedFolderId,
  loading,
  error,
  onSelectAll,
  onSelectFavorites,
  onSelectCollection,
  onSelectFolder,
  onToggleCollection,
  onToggleFolder,
  onCreateCollection,
  onCollectionMenu,
  onFolderMenu,
  tags,
  activeTagId,
  activeFilterCount,
  onSelectTag,
  onCreateTag,
  onTagMenu,
  onClearFilters
}: ExplorerSidebarProps) {
  const libraryActive = page === 'library' && selectedCollectionId === null

  const renderFolderNodes = (
    collectionId: string,
    parentId: string | null,
    depth: number
  ): ReactNode => {
    const folders = foldersByCollection[collectionId] ?? []
    return folders
      .filter(folder => folder.parentId === parentId)
      .map(folder => {
        const children = folders.filter(candidate => candidate.parentId === folder.id)
        const expanded = expandedFolders.has(folder.id)
        const active =
          page === 'library' &&
          selectedCollectionId === collectionId &&
          selectedFolderId === folder.id
        return (
          <div key={folder.id}>
            <div
              className="tree-row-wrap tree-folder-row"
              data-active={active || undefined}
              style={{ paddingLeft: `${8 + depth * 14}px` }}
              onContextMenu={event => {
                event.preventDefault()
                onFolderMenu(collectionId, folder, event.clientX, event.clientY)
              }}
            >
              <button
                type="button"
                className="tree-toggle"
                data-empty={children.length === 0 || undefined}
                disabled={children.length === 0}
                aria-label={expanded ? `Collapse ${folder.name}` : `Expand ${folder.name}`}
                aria-expanded={expanded}
                onClick={() => onToggleFolder(folder.id)}
              >
                {expanded ? (
                  <ChevronDownIcon width={11} height={11} />
                ) : (
                  <ChevronRightIcon width={11} height={11} />
                )}
              </button>
              <button
                type="button"
                className="tree-row-main"
                title={folder.name}
                onClick={() => onSelectFolder(collectionId, folder.id)}
              >
                <FolderIcon width={13} height={13} />
                <span className="tree-label">{folder.name}</span>
              </button>
              <span className="tree-count">{folder.imageCount}</span>
              <button
                type="button"
                className="tree-more"
                title="Folder actions"
                aria-label={`Actions for folder ${folder.name}`}
                onClick={event => {
                  event.stopPropagation()
                  const rect = event.currentTarget.getBoundingClientRect()
                  onFolderMenu(collectionId, folder, rect.left, rect.bottom + 2)
                }}
              >
                <MoreIcon width={13} height={13} />
              </button>
            </div>
            {expanded && children.length > 0
              ? renderFolderNodes(collectionId, folder.id, depth + 1)
              : null}
          </div>
        )
      })
  }

  return (
    <aside className="explorer" aria-label="Explorer">
      <div className="explorer-head">
        <span className="eyebrow">Explorer</span>
      </div>
      <div className="explorer-body">
        <button
          type="button"
          className="tree-row"
          data-active={libraryActive || undefined}
          onClick={onSelectAll}
        >
          <LibraryIcon width={14} height={14} />
          <span>All images</span>
        </button>
        <button
          type="button"
          className="tree-row"
          data-active={page === 'favorites' || undefined}
          onClick={onSelectFavorites}
        >
          <HeartIcon width={14} height={14} />
          <span>Favorites</span>
        </button>

        <div className="section-head">
          <span className="eyebrow">Collections</span>
          <button
            type="button"
            className="mini-btn"
            title="New collection"
            aria-label="New collection"
            onClick={onCreateCollection}
          >
            <PlusIcon width={13} height={13} />
          </button>
        </div>

        {error ? (
          <p className="explorer-error" role="alert">
            {error}
          </p>
        ) : null}

        {loading && collections.length === 0 ? (
          <p className="explorer-empty">Loading collections…</p>
        ) : null}

        {!loading && collections.length === 0 ? (
          <p className="explorer-empty">No collections yet</p>
        ) : null}

        <div className="tree-groups">
          {collections.map(collection => {
            const expanded = expandedCollections.has(collection.id)
            const folders = foldersByCollection[collection.id]
            const collectionActive =
              page === 'library' &&
              selectedCollectionId === collection.id &&
              selectedFolderId === null
            return (
              <div className="tree-group" key={collection.id}>
                <div
                  className="tree-row-wrap"
                  data-active={collectionActive || undefined}
                  onContextMenu={event => {
                    event.preventDefault()
                    onCollectionMenu(collection, event.clientX, event.clientY)
                  }}
                >
                  <button
                    type="button"
                    className="tree-toggle"
                    aria-label={expanded ? `Collapse ${collection.name}` : `Expand ${collection.name}`}
                    aria-expanded={expanded}
                    onClick={() => onToggleCollection(collection.id)}
                  >
                    {expanded ? (
                      <ChevronDownIcon width={11} height={11} />
                    ) : (
                      <ChevronRightIcon width={11} height={11} />
                    )}
                  </button>
                  <button
                    type="button"
                    className="tree-row-main"
                    title={collection.name}
                    onClick={() => onSelectCollection(collection.id)}
                  >
                    <CollectionIcon width={14} height={14} />
                    <span className="tree-label">{collection.name}</span>
                  </button>
                  <span className="tree-count">{collection.imageCount}</span>
                  <button
                    type="button"
                    className="tree-more"
                    title="Collection actions"
                    aria-label={`Actions for collection ${collection.name}`}
                    onClick={event => {
                      event.stopPropagation()
                      const rect = event.currentTarget.getBoundingClientRect()
                      onCollectionMenu(collection, rect.left, rect.bottom + 2)
                    }}
                  >
                    <MoreIcon width={13} height={13} />
                  </button>
                </div>
                {expanded ? (
                  <div className="tree-children">
                    {folders === undefined ? (
                      <p className="explorer-empty tree-empty">Loading…</p>
                    ) : folders.length === 0 ? (
                      <p className="explorer-empty tree-empty">No folders</p>
                    ) : (
                      renderFolderNodes(collection.id, null, 0)
                    )}
                  </div>
                ) : null}
              </div>
            )
          })}
        </div>

        <div className="section-head">
          <span className="eyebrow">Tags</span>
          <button
            type="button"
            className="mini-btn"
            title="New tag"
            aria-label="New tag"
            onClick={onCreateTag}
          >
            <PlusIcon width={13} height={13} />
          </button>
        </div>

        {tags.length === 0 ? (
          <p className="explorer-empty">No tags yet</p>
        ) : (
          <div className="tag-list">
            {tags.map(tag => (
              <div
                key={tag.id}
                className="tree-row-wrap tag-row"
                data-active={activeTagId === tag.id || undefined}
                onContextMenu={event => {
                  event.preventDefault()
                  onTagMenu(tag, event.clientX, event.clientY)
                }}
              >
                <button
                  type="button"
                  className="tree-row-main"
                  title={tag.name}
                  onClick={() => onSelectTag(tag.id)}
                >
                  <TagIcon width={12} height={12} />
                  <span className="tree-label">{tag.name}</span>
                </button>
                <span className="tree-count">{tag.imageCount}</span>
                <button
                  type="button"
                  className="tree-more"
                  title="Tag actions"
                  aria-label={`Actions for tag ${tag.name}`}
                  onClick={event => {
                    event.stopPropagation()
                    const rect = event.currentTarget.getBoundingClientRect()
                    onTagMenu(tag, rect.left, rect.bottom + 2)
                  }}
                >
                  <MoreIcon width={13} height={13} />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>
      <div className="explorer-foot">
        <div className="explorer-foot-head">
          <span className="eyebrow">Filters</span>
          {activeFilterCount > 0 ? (
            <button type="button" className="clear-filters" onClick={onClearFilters}>
              Clear
            </button>
          ) : null}
        </div>
        <p className="explorer-empty">
          {activeFilterCount > 0
            ? `${activeFilterCount} active filter${activeFilterCount === 1 ? '' : 's'}`
            : 'No active filters'}
        </p>
      </div>
    </aside>
  )
}
