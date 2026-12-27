import {
  useCallback,
  useDeferredValue,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode
} from 'react'
import { ContextMenu, type ContextMenuItem } from '../components/ContextMenu'
import {
  CloseIcon,
  HeartIcon,
  ImageIcon,
  ImportIcon,
  LibraryIcon,
  SearchIcon,
  SettingsIcon,
  SidebarIcon
} from '../components/Icons'
import { StatusBar } from '../components/StatusBar'
import { ImportSetDialog } from '../features/import/ImportSetDialog'
import { ImportSummary } from '../features/import/ImportSummary'
import { useImageImport } from '../features/import/useImageImport'
import * as libraryApi from '../features/library/api'
import { ConfirmDialog } from '../features/library/ConfirmDialog'
import { ExplorerSidebar } from '../features/library/ExplorerSidebar'
import { FilterBar } from '../features/library/FilterBar'
import { Gallery } from '../features/library/Gallery'
import { TextPromptDialog } from '../features/library/TextPromptDialog'
import { useExplorerData } from '../features/library/useExplorerData'
import { useFacets } from '../features/library/useFacets'
import {
  EMPTY_LIBRARY_FILTERS,
  type CollectionSummary,
  type FolderSummary,
  type GalleryFilters,
  type GalleryScope,
  type GallerySort,
  type LibraryFilterState,
  type TagListEntry
} from '../features/library/types'
import { useTheme, type OmarchyInfo } from '../features/settings/useTheme'

type Page = 'library' | 'favorites' | 'settings'

type DialogState =
  | { kind: 'create-collection' }
  | { kind: 'rename-collection'; collection: CollectionSummary }
  | { kind: 'delete-collection'; collection: CollectionSummary }
  | { kind: 'create-folder'; collectionId: string; parent: FolderSummary | null }
  | { kind: 'rename-folder'; collectionId: string; folder: FolderSummary }
  | { kind: 'delete-folder'; collectionId: string; folder: FolderSummary }
  | { kind: 'create-tag' }
  | { kind: 'rename-tag'; tag: TagListEntry }
  | { kind: 'delete-tag'; tag: TagListEntry }
  | null

function SettingsView({ omarchy, fontFamily }: { omarchy: OmarchyInfo; fontFamily: string }) {
  return (
    <div className="settings-view">
      <header className="toolbar">
        <h1 className="context-title">Settings</h1>
      </header>
      <div className="settings-body">
        <section className="settings-section">
          <span className="eyebrow">Appearance</span>
          <h2>Omarchy theme</h2>
          <p className="settings-note">
            OmaMuse always follows the active Omarchy theme and configured monospace font. Theme changes are picked
            up automatically; Tokyo Night is only used when the Omarchy theme cannot be read.
          </p>
          <dl className="fact-list">
            <dt>Theme</dt>
            <dd>{omarchy.theme ?? 'Tokyo Night (fallback)'}</dd>
            <dt>Mode</dt>
            <dd>{omarchy.available ? omarchy.mode : 'fallback'}</dd>
            <dt>Source</dt>
            <dd>{omarchy.available ? 'Omarchy state' : 'Bundled fallback'}</dd>
            <dt>Font</dt>
            <dd>{fontFamily}</dd>
          </dl>
        </section>
        <section className="settings-section">
          <span className="eyebrow">Library</span>
          <h2>Local only</h2>
          <p className="settings-note">
            Your images, collections, folders, tags and metadata stay on this computer. No account, cloud service
            or network connection is required.
          </p>
        </section>
      </div>
    </div>
  )
}

export default function App() {
  const [page, setPage] = useState<Page>('library')
  const [sidebarOpen, setSidebarOpen] = useState(true)
  const [search, setSearch] = useState('')
  const [selectedCollectionId, setSelectedCollectionId] = useState<string | null>(null)
  const [selectedFolderId, setSelectedFolderId] = useState<string | null>(null)
  const [selectedImageId, setSelectedImageId] = useState<string | null>(null)
  const [viewerOpen, setViewerOpen] = useState(false)
  const [refreshKey, setRefreshKey] = useState(0)
  const [facetsKey, setFacetsKey] = useState(0)
  const [filtersState, setFiltersState] = useState<LibraryFilterState>(EMPTY_LIBRARY_FILTERS)
  const [sort, setSort] = useState<GallerySort>('recent')
  const [notice, setNotice] = useState<string | null>(null)
  const [dialog, setDialog] = useState<DialogState>(null)
  const [explorerMenu, setExplorerMenu] = useState<{
    x: number
    y: number
    items: ContextMenuItem[]
  } | null>(null)
  const searchRef = useRef<HTMLInputElement>(null)

  const { omarchy, fontFamily } = useTheme()
  const {
    collections,
    foldersByCollection,
    expandedCollections,
    expandedFolders,
    loading: explorerLoading,
    error: explorerError,
    refreshAll,
    refreshCollections,
    loadFolders,
    expandCollection,
    toggleCollection,
    expandFolder,
    toggleFolder,
    forgetCollection
  } = useExplorerData()
  const {
    report: importReport,
    error: importError,
    importing,
    dragActive,
    pendingPaths,
    pickImages,
    confirmPendingSetImport,
    cancelPendingSetImport,
    clearReport: clearImportReport
  } = useImageImport()
  const { facets, tags } = useFacets(facetsKey)
  const deferredSearch = useDeferredValue(search)

  // After a batch import that created images, refresh the gallery, explorer
  // counts and filter facets; even an all-failed batch may have created the
  // default collection.
  useEffect(() => {
    if (!importReport || importReport.total === 0) return
    void refreshAll()
    setFacetsKey(key => key + 1)
    if (importReport.imported > 0) setRefreshKey(key => key + 1)
  }, [importReport, refreshAll])

  const focusSearch = useCallback(() => {
    if (page === 'settings') setPage('library')
    window.requestAnimationFrame(() => {
      searchRef.current?.focus()
      searchRef.current?.select()
    })
  }, [page])

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null
      const typing =
        target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target?.isContentEditable === true

      if (event.key === 'Escape' && typing && target) {
        target.blur()
        return
      }
      if (typing) return
      if (viewerOpen || dialog || pendingPaths) return

      const modified = (event.metaKey || event.ctrlKey) && !event.altKey
      if (event.key.toLowerCase() === 'f' && modified) {
        event.preventDefault()
        focusSearch()
        return
      }
      if (event.key.toLowerCase() === 'o' && modified) {
        event.preventDefault()
        if (page === 'settings') setPage('library')
        void pickImages()
        return
      }
      if (event.key === ',' && modified) {
        event.preventDefault()
        setPage('settings')
        return
      }
      if (event.key === '/') {
        event.preventDefault()
        focusSearch()
      }
    }

    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [focusSearch, pickImages, viewerOpen, dialog, pendingPaths, page])

  const selectAll = useCallback(() => {
    setPage('library')
    setSelectedCollectionId(null)
    setSelectedFolderId(null)
    setSelectedImageId(null)
  }, [])

  const selectFavorites = useCallback(() => {
    setPage('favorites')
    setSelectedImageId(null)
  }, [])

  const selectCollection = useCallback(
    (collectionId: string) => {
      setPage('library')
      setSelectedCollectionId(collectionId)
      setSelectedFolderId(null)
      setSelectedImageId(null)
      expandCollection(collectionId)
    },
    [expandCollection]
  )

  const selectFolder = useCallback(
    (collectionId: string, folderId: string) => {
      setPage('library')
      setSelectedCollectionId(collectionId)
      setSelectedFolderId(folderId)
      setSelectedImageId(null)
      expandCollection(collectionId)
    },
    [expandCollection]
  )

  const selectSettings = useCallback(() => setPage('settings'), [])
  const closeDialog = useCallback(() => setDialog(null), [])
  const closeExplorerMenu = useCallback(() => setExplorerMenu(null), [])

  const handleLibraryMutated = useCallback(() => {
    void refreshAll()
    setFacetsKey(key => key + 1)
  }, [refreshAll])

  const updateFilters = useCallback((patch: Partial<LibraryFilterState>) => {
    setFiltersState(previous => ({ ...previous, ...patch }))
  }, [])

  const clearFilters = useCallback(() => {
    setFiltersState(EMPTY_LIBRARY_FILTERS)
    setSearch('')
  }, [])

  const handleSelectTag = useCallback((tagId: string) => {
    setFiltersState(previous => ({
      ...previous,
      tagId: previous.tagId === tagId ? null : tagId
    }))
  }, [])

  const openTagMenu = useCallback((tag: TagListEntry, x: number, y: number) => {
    setExplorerMenu({
      x,
      y,
      items: [
        { label: 'Rename', onSelect: () => setDialog({ kind: 'rename-tag', tag }) },
        {
          label: 'Delete',
          danger: true,
          onSelect: () => setDialog({ kind: 'delete-tag', tag })
        }
      ]
    })
  }, [])

  const openCollectionMenu = useCallback(
    (collection: CollectionSummary, x: number, y: number) => {
      const index = collections.findIndex(candidate => candidate.id === collection.id)
      const canMoveUp = index > 0
      const canMoveDown = index >= 0 && index < collections.length - 1
      const moveCollection = async (direction: -1 | 1) => {
        try {
          await libraryApi.moveCollection(collection.id, direction)
          await refreshCollections()
        } catch (caught) {
          setNotice(caught instanceof Error ? caught.message : String(caught))
        }
      }
      setExplorerMenu({
        x,
        y,
        items: [
          {
            label: 'Move up',
            disabled: !canMoveUp,
            onSelect: () => void moveCollection(-1)
          },
          {
            label: 'Move down',
            disabled: !canMoveDown,
            onSelect: () => void moveCollection(1)
          },
          {
            label: 'New folder',
            onSelect: () =>
              setDialog({ kind: 'create-folder', collectionId: collection.id, parent: null })
          },
          {
            label: 'Rename',
            onSelect: () => setDialog({ kind: 'rename-collection', collection })
          },
          {
            label: 'Delete',
            danger: true,
            onSelect: () => setDialog({ kind: 'delete-collection', collection })
          }
        ]
      })
    },
    [collections, refreshCollections]
  )

  const openFolderMenu = useCallback(
    (collectionId: string, folder: FolderSummary, x: number, y: number) => {
      setExplorerMenu({
        x,
        y,
        items: [
          {
            label: 'New subfolder',
            onSelect: () => setDialog({ kind: 'create-folder', collectionId, parent: folder })
          },
          {
            label: 'Rename',
            onSelect: () => setDialog({ kind: 'rename-folder', collectionId, folder })
          },
          {
            label: 'Delete',
            danger: true,
            onSelect: () => setDialog({ kind: 'delete-folder', collectionId, folder })
          }
        ]
      })
    },
    []
  )

  const selectedCollection = selectedCollectionId
    ? collections.find(collection => collection.id === selectedCollectionId) ?? null
    : null
  const selectedFolder =
    selectedCollectionId && selectedFolderId
      ? (foldersByCollection[selectedCollectionId] ?? []).find(folder => folder.id === selectedFolderId) ?? null
      : null

  let scope: GalleryScope = 'all'
  let queryCollectionId: string | null = null
  let queryFolderId: string | null = null
  if (page === 'favorites') {
    scope = 'favorites'
  } else if (page === 'library' && selectedCollectionId) {
    queryCollectionId = selectedCollectionId
    if (selectedFolderId) {
      scope = 'folder'
      queryFolderId = selectedFolderId
    } else {
      scope = 'collection'
    }
  }

  const contextLabel =
    page === 'settings'
      ? 'Settings'
      : page === 'favorites'
        ? 'Favorites'
        : selectedFolder
          ? selectedFolder.name
          : selectedCollection
            ? selectedCollection.name
            : 'All images'

  const activeFilterCount =
    (search.trim() ? 1 : 0) + Object.values(filtersState).filter(value => value !== null).length

  const galleryFilters = useMemo<GalleryFilters>(
    () => ({
      search: deferredSearch.trim() ? deferredSearch.trim() : null,
      ...filtersState
    }),
    [deferredSearch, filtersState]
  )

  const importButton = (
    <button
      type="button"
      className="action-btn"
      disabled={importing}
      onClick={() => void pickImages()}
    >
      <ImportIcon width={14} height={14} />
      <span>{importing ? 'Importing…' : 'Import images'}</span>
    </button>
  )

  let emptyState: ReactNode
  if (activeFilterCount > 0) {
    emptyState = (
      <div className="empty-state">
        <span className="empty-icon" aria-hidden>
          <SearchIcon width={20} height={20} />
        </span>
        <h2>No matching images</h2>
        <p>No images match the current search and filters.</p>
        <button type="button" className="action-btn" onClick={clearFilters}>
          Clear filters
        </button>
      </div>
    )
  } else if (scope === 'favorites') {
    emptyState = (
      <div className="empty-state">
        <span className="empty-icon" aria-hidden>
          <HeartIcon width={20} height={20} />
        </span>
        <h2>No favorites yet</h2>
        <p>Mark images as favorites and they will gather here.</p>
      </div>
    )
  } else if (scope === 'collection') {
    emptyState = (
      <div className="empty-state">
        <span className="empty-icon" aria-hidden>
          <ImageIcon width={20} height={20} />
        </span>
        <h2>This collection is empty</h2>
        <p>Images moved or imported into {selectedCollection?.name ?? 'this collection'} will appear here.</p>
      </div>
    )
  } else if (scope === 'folder') {
    emptyState = (
      <div className="empty-state">
        <span className="empty-icon" aria-hidden>
          <ImageIcon width={20} height={20} />
        </span>
        <h2>This folder is empty</h2>
        <p>Images in {selectedFolder?.name ?? 'this folder'} and its subfolders will appear here.</p>
      </div>
    )
  } else {
    emptyState = (
      <div className="empty-state">
        <span className="empty-icon" aria-hidden>
          <ImageIcon width={20} height={20} />
        </span>
        <h2>Your library is empty</h2>
        <p>Import images to start building your visual inspiration library.</p>
        {importButton}
      </div>
    )
  }

  return (
    <div className="app">
      <div className="shell" data-sidebar={sidebarOpen ? 'open' : 'closed'}>
        <nav className="rail" aria-label="Primary">
          <div className="rail-group">
            <button
              type="button"
              className="rail-btn"
              title={sidebarOpen ? 'Hide explorer' : 'Show explorer'}
              aria-label={sidebarOpen ? 'Hide explorer' : 'Show explorer'}
              aria-pressed={sidebarOpen}
              onClick={() => setSidebarOpen(open => !open)}
            >
              <SidebarIcon width={15} height={15} />
            </button>
            <span className="rail-rule" aria-hidden />
            <button
              type="button"
              className="rail-btn"
              title="Library"
              aria-label="Library"
              data-active={page === 'library' && selectedCollectionId === null ? true : undefined}
              aria-current={page === 'library' && selectedCollectionId === null ? 'page' : undefined}
              onClick={selectAll}
            >
              <LibraryIcon width={15} height={15} />
            </button>
            <button
              type="button"
              className="rail-btn"
              title="Favorites"
              aria-label="Favorites"
              data-active={page === 'favorites' || undefined}
              aria-current={page === 'favorites' ? 'page' : undefined}
              onClick={selectFavorites}
            >
              <HeartIcon width={15} height={15} />
            </button>
            <button type="button" className="rail-btn" title="Search (/)" aria-label="Search" onClick={focusSearch}>
              <SearchIcon width={15} height={15} />
            </button>
          </div>
          <div className="rail-group">
            <button
              type="button"
              className="rail-btn"
              title="Settings (Ctrl+,)"
              aria-label="Settings"
              data-active={page === 'settings' || undefined}
              aria-current={page === 'settings' ? 'page' : undefined}
              onClick={selectSettings}
            >
              <SettingsIcon width={15} height={15} />
            </button>
          </div>
        </nav>

        {sidebarOpen ? (
          <ExplorerSidebar
            page={page}
            collections={collections}
            foldersByCollection={foldersByCollection}
            expandedCollections={expandedCollections}
            expandedFolders={expandedFolders}
            selectedCollectionId={selectedCollectionId}
            selectedFolderId={selectedFolderId}
            loading={explorerLoading}
            error={explorerError}
            onSelectAll={selectAll}
            onSelectFavorites={selectFavorites}
            onSelectCollection={selectCollection}
            onSelectFolder={selectFolder}
            onToggleCollection={toggleCollection}
            onToggleFolder={toggleFolder}
            onCreateCollection={() => setDialog({ kind: 'create-collection' })}
            onCollectionMenu={openCollectionMenu}
            onFolderMenu={openFolderMenu}
            tags={tags}
            activeTagId={filtersState.tagId}
            activeFilterCount={activeFilterCount}
            onSelectTag={handleSelectTag}
            onCreateTag={() => setDialog({ kind: 'create-tag' })}
            onTagMenu={openTagMenu}
            onClearFilters={clearFilters}
          />
        ) : null}

        <main className="main">
          {page === 'settings' ? (
            <SettingsView omarchy={omarchy} fontFamily={fontFamily} />
          ) : (
            <>
              <header className="toolbar">
                <h1 className="context-title">{contextLabel}</h1>
                <div className="toolbar-right">
                  <button
                    type="button"
                    className="action-btn"
                    title="Import images (Ctrl+O)"
                    aria-label="Import images"
                    disabled={importing}
                    onClick={() => void pickImages()}
                  >
                    <ImportIcon width={13} height={13} />
                    <span>{importing ? 'Importing…' : 'Import'}</span>
                  </button>
                  <div className="search">
                    <SearchIcon className="search-icon" width={14} height={14} />
                    <input
                      ref={searchRef}
                      type="search"
                      value={search}
                      onChange={event => setSearch(event.target.value)}
                      placeholder="Search images"
                      aria-label="Search images"
                      spellCheck={false}
                      autoComplete="off"
                    />
                    {search ? (
                      <button
                        type="button"
                        className="search-clear"
                        aria-label="Clear search"
                        onClick={() => {
                          setSearch('')
                          searchRef.current?.focus()
                        }}
                      >
                        <CloseIcon width={12} height={12} />
                      </button>
                    ) : (
                      <kbd className="search-kbd" aria-hidden>
                        /
                      </kbd>
                    )}
                  </div>
                </div>
              </header>

              <FilterBar
                filters={filtersState}
                facets={facets}
                tags={tags}
                sort={sort}
                activeCount={activeFilterCount}
                onChange={updateFilters}
                onSortChange={setSort}
                onClear={clearFilters}
              />

              <section className="content">
                {notice ? (
                  <div className="gallery-notice" role="alert">
                    <span>{notice}</span>
                    <button
                      type="button"
                      className="icon-btn"
                      aria-label="Dismiss message"
                      title="Dismiss"
                      onClick={() => setNotice(null)}
                    >
                      <CloseIcon width={11} height={11} />
                    </button>
                  </div>
                ) : null}
                <ImportSummary report={importReport} error={importError} onDismiss={clearImportReport} />
                <Gallery
                  scope={scope}
                  collectionId={queryCollectionId}
                  folderId={queryFolderId}
                  filters={galleryFilters}
                  sort={sort}
                  refreshKey={refreshKey}
                  selectedImageId={selectedImageId}
                  onSelectImage={setSelectedImageId}
                  onMutated={handleLibraryMutated}
                  onViewerOpenChange={setViewerOpen}
                  emptyState={emptyState}
                />
              </section>
            </>
          )}
        </main>
      </div>

      {dragActive ? (
        <div className="drop-overlay" role="presentation">
          <div className="drop-card">
            <ImportIcon width={22} height={22} />
            <span>Drop images to import</span>
          </div>
        </div>
      ) : null}

      {pendingPaths ? (
        <ImportSetDialog
          paths={pendingPaths}
          onConfirm={confirmPendingSetImport}
          onClose={cancelPendingSetImport}
        />
      ) : null}

      {explorerMenu ? (
        <ContextMenu
          x={explorerMenu.x}
          y={explorerMenu.y}
          items={explorerMenu.items}
          onClose={closeExplorerMenu}
        />
      ) : null}

      {dialog?.kind === 'create-collection' ? (
        <TextPromptDialog
          title="New collection"
          label="Collection name"
          placeholder="e.g. UI Design"
          confirmLabel="Create"
          onClose={closeDialog}
          onSubmit={async name => {
            await libraryApi.createCollection(name)
            await refreshCollections()
          }}
        />
      ) : null}

      {dialog?.kind === 'rename-collection' ? (
        <TextPromptDialog
          title="Rename collection"
          label="Collection name"
          initialValue={dialog.collection.name}
          confirmLabel="Rename"
          onClose={closeDialog}
          onSubmit={async name => {
            await libraryApi.renameCollection(dialog.collection.id, name)
            await refreshCollections()
          }}
        />
      ) : null}

      {dialog?.kind === 'delete-collection' ? (
        <ConfirmDialog
          title="Delete collection"
          confirmLabel="Delete collection"
          danger
          onClose={closeDialog}
          onConfirm={async () => {
            await libraryApi.deleteCollection(dialog.collection.id)
            forgetCollection(dialog.collection.id)
            await refreshCollections()
            if (selectedCollectionId === dialog.collection.id) {
              setSelectedCollectionId(null)
              setSelectedFolderId(null)
              setSelectedImageId(null)
            }
            setRefreshKey(key => key + 1)
          }}
        >
          <p>
            Delete the collection <strong>{dialog.collection.name}</strong>?
          </p>
          <p>Only empty collections can be deleted. Move or delete its images and folders first.</p>
        </ConfirmDialog>
      ) : null}

      {dialog?.kind === 'create-folder' ? (
        <TextPromptDialog
          title={dialog.parent ? 'New subfolder' : 'New folder'}
          label="Folder name"
          placeholder="e.g. Living Room"
          confirmLabel="Create"
          onClose={closeDialog}
          onSubmit={async name => {
            await libraryApi.createFolder(dialog.collectionId, dialog.parent?.id ?? null, name)
            await loadFolders(dialog.collectionId)
            expandCollection(dialog.collectionId, true)
            if (dialog.parent) expandFolder(dialog.parent.id)
          }}
        />
      ) : null}

      {dialog?.kind === 'rename-folder' ? (
        <TextPromptDialog
          title="Rename folder"
          label="Folder name"
          initialValue={dialog.folder.name}
          confirmLabel="Rename"
          onClose={closeDialog}
          onSubmit={async name => {
            await libraryApi.renameFolder(dialog.folder.id, name)
            await loadFolders(dialog.collectionId)
          }}
        />
      ) : null}

      {dialog?.kind === 'create-tag' ? (
        <TextPromptDialog
          title="New tag"
          label="Tag name"
          placeholder="e.g. Minimalist"
          confirmLabel="Create"
          onClose={closeDialog}
          onSubmit={async name => {
            await libraryApi.createTag(name)
            setFacetsKey(key => key + 1)
          }}
        />
      ) : null}

      {dialog?.kind === 'rename-tag' ? (
        <TextPromptDialog
          title="Rename tag"
          label="Tag name"
          initialValue={dialog.tag.name}
          confirmLabel="Rename"
          onClose={closeDialog}
          onSubmit={async name => {
            await libraryApi.renameTag(dialog.tag.id, name)
            setFacetsKey(key => key + 1)
            setRefreshKey(key => key + 1)
          }}
        />
      ) : null}

      {dialog?.kind === 'delete-tag' ? (
        <ConfirmDialog
          title="Delete tag"
          confirmLabel="Delete tag"
          danger
          onClose={closeDialog}
          onConfirm={async () => {
            await libraryApi.deleteTag(dialog.tag.id)
            if (filtersState.tagId === dialog.tag.id) {
              setFiltersState(previous => ({ ...previous, tagId: null }))
            }
            setFacetsKey(key => key + 1)
            setRefreshKey(key => key + 1)
          }}
        >
          <p>
            Delete the tag <strong>{dialog.tag.name}</strong>?
          </p>
          <p>
            This removes the tag from {dialog.tag.imageCount} image
            {dialog.tag.imageCount === 1 ? '' : 's'}. Images and their files are never deleted.
          </p>
        </ConfirmDialog>
      ) : null}

      {dialog?.kind === 'delete-folder' ? (
        <ConfirmDialog
          title="Delete folder"
          confirmLabel="Delete folder"
          danger
          onClose={closeDialog}
          onConfirm={async () => {
            await libraryApi.deleteFolder(dialog.folder.id)
            await loadFolders(dialog.collectionId)
            if (selectedFolderId === dialog.folder.id) {
              setSelectedFolderId(null)
              setSelectedImageId(null)
            }
            setRefreshKey(key => key + 1)
          }}
        >
          <p>
            Delete the folder <strong>{dialog.folder.name}</strong>?
          </p>
          <p>
            Images in this folder move to the collection root. Subfolders move up one level. Original image
            files are never deleted.
          </p>
        </ConfirmDialog>
      ) : null}

      <StatusBar
        context={contextLabel}
        theme={omarchy.theme}
        mode={omarchy.mode}
        followingOmarchy={omarchy.available}
      />
    </div>
  )
}
