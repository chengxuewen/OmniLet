#ifndef OMNILET_IOS_H
#define OMNILET_IOS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*omnilet_ios_event_cb)(void *user_data, uint32_t kind, const char *message);

uint32_t omnilet_ios_abi_version(void);
void *omnilet_ios_create(const char *data_dir, omnilet_ios_event_cb cb, void *user_data);
int32_t omnilet_ios_open(void *handle, const char *package_dir);
int32_t omnilet_ios_attach_view(void *handle, void *native_view);
int32_t omnilet_ios_foreground(void *handle);
int32_t omnilet_ios_background(void *handle);
int32_t omnilet_ios_post_event(void *handle, const char *event_json);
int32_t omnilet_ios_storage_set(void *handle, const char *key, const char *value);
char *omnilet_ios_storage_get(void *handle, const char *key);
void omnilet_ios_free_string(char *value);
int32_t omnilet_ios_destroy(void *handle);

#ifdef __cplusplus
}
#endif

#endif /* OMNILET_IOS_H */
