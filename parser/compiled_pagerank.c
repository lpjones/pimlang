#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include "pim_ops.h"

// CSR format example:
// graph: (0, 1), (0, 2), (1, 2), (2, 0)
// offsets = [0, 2, 3, 4]
// edges = [1, 2, 2, 0]
// to get edges of vertex 1:
// offsets[1] = 2, offsets[2] = 3 -> edges are edges[2] = 2; (1, 2)
// to get edges of vertex 0:
// offsets[0] = 0, offsets[1] = 2 -> edges are edges[0] = 1, edges[1] = 2; (0, 1), (0, 2)
void push(int **arr, int val, int *len, int *cap) {
    if (*len >= *cap) {
        *cap *= 2;
        *arr = realloc(*arr, *cap * sizeof(int));
    }
    (*arr)[(*len)++] = val;
}

// Merges the two sorted halves [lo, mid) and [mid, hi) into one sorted run.
// dst_verts is moved exactly the same way as src_verts, so each edge's
// source and destination stay at the same index.
void merge(int *src_verts, int *dst_verts, int *tmp_src, int *tmp_dst,
           int lo, int mid, int hi) {
    int i = lo;  // next edge in the left half
    int j = mid; // next edge in the right half
    int k = lo;  // next free slot in tmp

    // take the smaller source from the front of either half
    while (i < mid && j < hi) {
        // <= (not <) keeps edges with the same source in their original order
        if (src_verts[i] <= src_verts[j]) {
            tmp_src[k] = src_verts[i];
            tmp_dst[k] = dst_verts[i];
            i++;
        } else {
            tmp_src[k] = src_verts[j];
            tmp_dst[k] = dst_verts[j];
            j++;
        }
        k++;
    }

    // one half ran out; copy what's left of the other
    while (i < mid) {
        tmp_src[k] = src_verts[i];
        tmp_dst[k] = dst_verts[i];
        i++;
        k++;
    }
    while (j < hi) {
        tmp_src[k] = src_verts[j];
        tmp_dst[k] = dst_verts[j];
        j++;
        k++;
    }

    // copy the merged run back into the real arrays
    for (k = lo; k < hi; k++) {
        src_verts[k] = tmp_src[k];
        dst_verts[k] = tmp_dst[k];
    }
}

// Sorts the edges in [lo, hi) by source vertex.
void merge_sort(int *src_verts, int *dst_verts, int *tmp_src, int *tmp_dst,
                int lo, int hi) {
    if (hi - lo < 2) {
        return; // 0 or 1 edges are already sorted
    }
    int mid = lo + (hi - lo) / 2;
    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, lo, mid);
    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, mid, hi);
    merge(src_verts, dst_verts, tmp_src, tmp_dst, lo, mid, hi);
}

// Sorts edges by source vertex in increasing order, keeping each
// dst_verts[i] paired with its src_verts[i].
void sort(int *src_verts, int *dst_verts, int len) {
    if (len < 2) {
        return;
    }
    // scratch space for merging, allocated once for the whole sort
    int *tmp_src = (int *)malloc(len * sizeof(int));
    int *tmp_dst = (int *)malloc(len * sizeof(int));
    if (tmp_src == NULL || tmp_dst == NULL) {
        printf("Error allocating memory for sort\n");
        exit(1);
    }

    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, 0, len);

    free(tmp_src);
    free(tmp_dst);
}

void read_graph(char *path, int **offsets, int **edges, int *num_verts, int *num_edges) {
    FILE* file = fopen(path, "r");
    if (file == NULL) { printf("Error reading file\n"); exit(1); }

    int *src_verts = (int *)malloc(4096 * sizeof(int));
    int *dst_verts = (int *)malloc(4096 * sizeof(int));
    int src_len = 0;
    int src_cap = 4096;
    int dst_len = 0;
    int dst_cap = 4096;

    int v1;
    int v2;

    while (fscanf(file, "%d %d", &v1, &v2) == 2) {
        push(&src_verts, v1, &src_len, &src_cap);
        push(&dst_verts, v2, &dst_len, &dst_cap);
        // printf("vert len: %d\n", vert_len);
    }
    fclose(file);
    sort(src_verts, dst_verts, src_len);

    int max_vert = 0;
    for (int i = 0; i < src_len; i++) {
        if (src_verts[i] > max_vert) {
            max_vert = src_verts[i];
        }
        if (dst_verts[i] > max_vert) {
            max_vert = dst_verts[i];
        }
    }
    // for (int i = 0; i < src_len; i++) {
    //     printf("%d %d\n", src_verts[i], dst_verts[i]);
    // }
    // fill in offsets and edges
    *edges = dst_verts;
    *offsets = (int *)malloc((max_vert + 2) * sizeof(int));
    int i = 0;

    for (int v = 0; v <= max_vert + 1; v++) {
        while (i < src_len && src_verts[i] < v) {
            i++;
        }
        (*offsets)[v] = i;
    }
    *num_verts = max_vert + 1;
    *num_edges = src_len;
    free(src_verts);
    
}



int main(void) {
    pim_init();

    int* offsets = 0;
    int* edges = 0;
    int num_edges = 0;
    int num_verts = 0;
    read_graph(email-Eu-core.txt, offsets, edges, num_verts, num_edges);
    float* pageranks = pim_alloc(1004 * sizeof(float));
    if (!pageranks) exit(1);
    memset(pageranks, 0, 1004 * sizeof(float));
    pageranks[0] = 0;
    float* next_pageranks = pim_alloc(1004 * sizeof(float));
    if (!next_pageranks) exit(1);
    memset(next_pageranks, 0, 1004 * sizeof(float));
    next_pageranks[0] = 0;
    float diff = 0.0f;
    float e = 0.0001f;
    int max_iteration = 100;
    int v = 0;
    while ((v < num_verts)) {
        (pageranks[v]) = (1.0f / num_verts);
        (next_pageranks[v]) = (0.15f / num_verts);
        v = (v + 1);
    }
    int count = 0;
    bool first_run = true;
    while ((first_run || ((count < max_iteration) && (diff > e)))) {
        v = 0;
        while ((v < num_verts)) {
            int out_degree = ((offsets[(v + 1)]) - (offsets[v]));
            float delta = ((0.85f * (pageranks[v])) / out_degree);
            int w = 0;
            while ((w < out_degree)) {
                int neighbor = (edges[((offsets[v]) + w)]);
                (next_pageranks[neighbor]) = ((next_pageranks[neighbor]) + delta);
                w = (w + 1);
            }
            v = (v + 1);
        }
        diff = 0.0f;
        v = 0;
        while ((v < num_verts)) {
            diff = (diff + fabsf(((next_pageranks[v]) - (pageranks[v]))));
            (pageranks[v]) = (next_pageranks[v]);
            (next_pageranks[v]) = (0.15f / num_verts);
            v = (v + 1);
        }
        count = (count + 1);
    }
    v = 0;
    while ((v < 1004)) {
        printf("%f\n", (pageranks[v]));
        v = (v + 1);
    }
    pim_free(next_pageranks);
    pim_free(pageranks);

    return 0;
}

