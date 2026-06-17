#ifndef FRAILBOX_BUDDY_H
#define FRAILBOX_BUDDY_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Minimum block size (must be power of 2, >= sizeof(void*)) */
#define BUDDY_MIN_BLOCK_SIZE 32

/* Block header stored at the start of each free block */
typedef struct buddy_block {
    struct buddy_block *next;  /* next free block in this size class */
    size_t size;               /* total block size including header (power of 2) */
    int free;                  /* 1 if free, 0 if allocated */
} buddy_block_t;

/* Buddy allocator statistics */
typedef struct buddy_stats {
    uint64_t total_allocated;
    uint64_t total_freed;
    uint64_t current_usage;
    uint64_t peak_usage;
    uint64_t allocation_count;
    uint64_t deallocation_count;
    uint64_t split_count;
    uint64_t coalesce_count;
    uint64_t total_capacity;
    uint64_t free_blocks;
    uint64_t used_blocks;
} buddy_stats_t;

/* Opaque buddy allocator handle */
typedef struct buddy_allocator {
    buddy_block_t  **free_lists;   /* array of free lists, one per order */
    void              *memory;      /* base of managed memory region */
    size_t             total_size;  /* total managed memory size */
    size_t             min_order;   /* log2(BUDDY_MIN_BLOCK_SIZE) */
    size_t             max_order;   /* log2(total_size) */
    buddy_stats_t      stats;
} buddy_allocator_t;

/**
 * Create a buddy allocator managing a memory region of the given size.
 * Size is rounded up to the next power of 2 internally.
 * Returns NULL on failure.
 */
buddy_allocator_t *buddy_create(size_t size);

/**
 * Destroy a buddy allocator and free all associated resources.
 */
void buddy_destroy(buddy_allocator_t *buddy);

/**
 * Allocate `size` bytes from the buddy allocator.
 * Returns NULL if allocation fails.
 */
void *buddy_alloc(buddy_allocator_t *buddy, size_t size);

/**
 * Free a previously allocated block.
 * The pointer must have been returned by buddy_alloc() on this allocator.
 */
void buddy_free(buddy_allocator_t *buddy, void *ptr);

/**
 * Get fragmentation and usage statistics for the buddy allocator.
 */
buddy_stats_t buddy_stats(const buddy_allocator_t *buddy);

#ifdef __cplusplus
}
#endif

#endif /* FRAILBOX_BUDDY_H */
