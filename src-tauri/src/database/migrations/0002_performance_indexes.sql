-- Phase 7: indexes supporting sort/filter queries and explorer ordering.

CREATE INDEX idx_images_updated_at ON images(updated_at);
CREATE INDEX idx_images_file_size ON images(file_size);
CREATE INDEX idx_collections_sort_order ON collections(sort_order);
CREATE INDEX idx_folders_sort_order ON folders(collection_id, parent_id, sort_order);
