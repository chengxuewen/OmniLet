#ifndef OMNILET_ABI_H
#define OMNILET_ABI_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

#define OMNILET_ABI_VERSION 1

#define OM_OK 0

#define OM_ERR_INVALID_ARG 1

#define OM_ERR_INVALID_STATE 2

#define OM_ERR_VERIFY 3

#define OM_ERR_IO 4

#define OM_ERR_UNSUPPORTED 5

#define OM_ERR_INTERNAL 6

#define OM_EVENT_READY 1

#define OM_EVENT_FOREGROUND 2

#define OM_EVENT_BACKGROUND 3

#define OM_EVENT_DESTROYED 4

#define OM_EVENT_ERROR 5

#define OM_EVENT_FRAME 6

typedef struct OmContainer OmContainer;

typedef struct OmAbiConfig {
  uint32_t struct_size;
  const char *data_dir;
} OmAbiConfig;

typedef void (*OmEventCallback)(void *user_data, uint32_t kind, const char *message);

uint32_t om_abi_version(void);

int32_t om_container_create(const struct OmAbiConfig *config, struct OmContainer **out);

int32_t om_container_destroy(struct OmContainer *container);

int32_t om_container_attach_view(struct OmContainer *container, void *native_view);

int32_t om_container_detach_view(struct OmContainer *container);

int32_t om_container_open(struct OmContainer *container, const char *package_dir);

int32_t om_container_foreground(struct OmContainer *container);

int32_t om_container_background(struct OmContainer *container);

int32_t om_container_set_event_callback(struct OmContainer *container,
                                        OmEventCallback callback,
                                        void *user_data);

int32_t om_container_post_event(struct OmContainer *container, const char *event_json);

#endif  /* OMNILET_ABI_H */
