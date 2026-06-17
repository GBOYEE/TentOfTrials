#include "buddy.h"
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

/*
 * Buddy allocator implementation.
 *
 * Memory layout:
 *   [buddy_allocator_t struct][free_lists array][managed memory region]
 *
 * The managed memory region is divided into power-of-2 sized blocks.
 * Each block has a buddy_block_t header at the start when free.
 * Allocated blocks return a pointer just past the header.
 *
 * Free lists are indexed by order, where order N corresponds to
 * block size = BUDDY_MIN_BLOCK_SIZE << N.
 */

/* Align up to next power of 2 */
static size_t next_power_of_2(size_t v) {
    v--;
    v |= v >> 1;
    v |= v >> 2;
    v |= v >> 4;
    v |= v >> 8;
    v |= v >> 16;
    v |= v >> 32;
    v++;
    return v;
}

/* log2 for power-of-2 values */
static size_t log2_pow2(size_t v) {
    size_t r = 0;
    while (v > 1) { v >>= 1; r++; }
    return r;
}

/* Get pointer to the block at a given offset */
static buddy_block_t *block_at(buddy_allocator_t *buddy, size_t offset) {
    return (buddy_block_t *)((char *)buddy->memory + offset);
}

/* Get the buddy (partner) block offset for a given block */
static size_t buddy_offset(size_t offset, size_t block_size) {
    return offset ^ block_size;
}

buddy_allocator_t *buddy_create(size_t size) {
    /* Round size up to next power of 2, minimum BUDDY_MIN_BLOCK_SIZE */
    size_t total_size = next_power_of_2(size);
    if (total_size < BUDDY_MIN_BLOCK_SIZE) {
        total_size = BUDDY_MIN_BLOCK_SIZE;
    }

    size_t min_order = log2_pow2(BUDDY_MIN_BLOCK_SIZE);
    size_t max_order = log2_pow2(total_size);
    size_t num_orders = max_order - min_order + 1;

    /* Allocate everything in one chunk: struct + free_lists + memory */
    size_t alloc_size = sizeof(buddy_allocator_t)
                      + num_orders * sizeof(buddy_block_t *)
                      + total_size;

    void *raw = calloc(1, alloc_size);
    if (!raw) return NULL;

    buddy_allocator_t *buddy = (buddy_allocator_t *)raw;
    buddy->free_lists = (buddy_block_t **)((char *)raw + sizeof(buddy_allocator_t));
    buddy->memory = (char *)raw + sizeof(buddy_allocator_t)
                   + num_orders * sizeof(buddy_block_t *);
    buddy->total_size = total_size;
    buddy->min_order = min_order;
    buddy->max_order = max_order;
    buddy->stats.total_capacity = total_size;

    /* Initialize all free lists to NULL */
    for (size_t i = 0; i < num_orders; i++) {
        buddy->free_lists[i] = NULL;
    }

    /* Create the initial free block spanning the entire memory region */
    buddy_block_t *initial = (buddy_block_t *)buddy->memory;
    initial->size = total_size;
    initial->free = 1;
    initial->next = NULL;

    buddy->free_lists[max_order - min_order] = initial;
    buddy->stats.free_blocks = 1;

    return buddy;
}

void buddy_destroy(buddy_allocator_t *buddy) {
    if (!buddy) return;
    /* Everything was allocated in one calloc, so just free the struct pointer */
    free(buddy);
}

static buddy_block_t *find_free_block(buddy_allocator_t *buddy, size_t order) {
    size_t idx = order - buddy->min_order;
    if (idx >= (buddy->max_order - buddy->min_order + 1)) return NULL;
    return buddy->free_lists[idx];
}

static void remove_from_free_list(buddy_allocator_t *buddy, size_t order,
                                   buddy_block_t *block) {
    size_t idx = order - buddy->min_order;
    buddy_block_t **pp = &buddy->free_lists[idx];
    while (*pp) {
        if (*pp == block) {
            *pp = block->next;
            return;
        }
        pp = &(*pp)->next;
    }
}

static void add_to_free_list(buddy_allocator_t *buddy, size_t order,
                              buddy_block_t *block) {
    size_t idx = order - buddy->min_order;
    block->next = buddy->free_lists[idx];
    block->free = 1;
    buddy->free_lists[idx] = block;
}

static buddy_block_t *split_block(buddy_allocator_t *buddy, buddy_block_t *block,
                                   size_t current_order, size_t target_order) {
    size_t block_size = block->size;

    while (current_order > target_order) {
        current_order--;
        block_size >>= 1;

        /* Create the buddy (right half) */
        buddy_block_t *buddy_block = (buddy_block_t *)((char *)block + block_size);
        buddy_block->size = block_size;
        buddy_block->free = 1;
        buddy_block->next = NULL;

        /* Shrink the original block */
        block->size = block_size;

        /* Add the buddy to the free list for this order */
        add_to_free_list(buddy, current_order, buddy_block);

        buddy->stats.split_count++;
    }

    return block;
}

void *buddy_alloc(buddy_allocator_t *buddy, size_t size) {
    if (!buddy || size == 0) return NULL;

    /* Space needed: header + requested size, rounded up to min block size */
    size_t needed = size + sizeof(buddy_block_t);
    if (needed < BUDDY_MIN_BLOCK_SIZE) needed = BUDDY_MIN_BLOCK_SIZE;
    needed = next_power_of_2(needed);

    if (needed > buddy->total_size) return NULL;

    size_t target_order = log2_pow2(needed);

    /* Find the smallest available block >= target_order */
    size_t found_order = 0;
    buddy_block_t *block = NULL;
    for (size_t order = target_order; order <= buddy->max_order; order++) {
        block = find_free_block(buddy, order);
        if (block) {
            found_order = order;
            break;
        }
    }

    if (!block) return NULL;

    /* Remove from its current free list */
    remove_from_free_list(buddy, found_order, block);

    /* Split down to target size if needed */
    if (found_order > target_order) {
        block = split_block(buddy, block, found_order, target_order);
    }

    /* Mark as allocated */
    block->free = 0;
    block->next = NULL;

    /* Update stats */
    buddy->stats.total_allocated += block->size;
    buddy->stats.current_usage += block->size;
    buddy->stats.allocation_count++;
    buddy->stats.used_blocks++;
    buddy->stats.free_blocks--;

    if (buddy->stats.current_usage > buddy->stats.peak_usage) {
        buddy->stats.peak_usage = buddy->stats.current_usage;
    }

    /* Return pointer past the header */
    return (char *)block + sizeof(buddy_block_t);
}

void buddy_free(buddy_allocator_t *buddy, void *ptr) {
    if (!buddy || !ptr) return;

    /* Get the block header */
    buddy_block_t *block = (buddy_block_t *)((char *)ptr - sizeof(buddy_block_t));

    if (block->free) return; /* double free */

    size_t block_size = block->size;
    size_t order = log2_pow2(block_size);

    /* Update stats */
    buddy->stats.total_freed += block_size;
    buddy->stats.current_usage -= block_size;
    buddy->stats.deallocation_count++;
    buddy->stats.used_blocks--;
    buddy->stats.free_blocks++;

    /* Try to coalesce with buddy */
    while (order < buddy->max_order) {
        size_t offset = (size_t)((char *)block - (char *)buddy->memory);
        size_t buddy_off = buddy_offset(offset, block_size);

        /* Check buddy is within bounds */
        if (buddy_off + block_size > buddy->total_size) break;

        buddy_block_t *buddy_block = block_at(buddy, buddy_off);

        /* Can only coalesce if buddy is free and same size */
        if (!buddy_block->free || buddy_block->size != block_size) break;

        /* Remove buddy from its free list */
        remove_from_free_list(buddy, order, buddy_block);

        /* Merge: use the lower address as the new block */
        if (buddy_off < offset) {
            block = buddy_block;
        }
        block_size <<= 1;
        block->size = block_size;
        block->free = 1;
        order++;

        buddy->stats.coalesce_count++;
        buddy->stats.free_blocks--;
    }

    /* Add the (possibly coalesced) block to its free list */
    add_to_free_list(buddy, order, block);
}

buddy_stats_t buddy_stats(const buddy_allocator_t *buddy) {
    if (!buddy) {
        buddy_stats_t zero = {0};
        return zero;
    }
    return buddy->stats;
}
