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

void *omnilet_ios_hmi_create(const char *hmi_dir, uint32_t width, uint32_t height, float scale);
int32_t omnilet_ios_hmi_destroy(void *handle);
int32_t omnilet_ios_hmi_resize(void *handle, uint32_t width, uint32_t height);
uint32_t omnilet_ios_hmi_width(void *handle);
uint32_t omnilet_ios_hmi_height(void *handle);
int32_t omnilet_ios_hmi_render_into(void *handle, uint8_t *out, uint32_t capacity, uint32_t *out_len);
int32_t omnilet_ios_hmi_tap(void *handle, float x, float y);
int32_t omnilet_ios_hmi_tap_section(void *handle, int32_t index);
int32_t omnilet_ios_hmi_selected_section(void *handle);
int32_t omnilet_ios_hmi_pointer_tap(void *handle, float x, float y);
char *omnilet_ios_hmi_input_value(void *handle);
int32_t omnilet_ios_hmi_input_caret(void *handle);
int32_t omnilet_ios_hmi_insert_text(void *handle, const char *text);
int32_t omnilet_ios_hmi_backspace(void *handle);
int32_t omnilet_ios_hmi_confirm(void *handle);
int32_t omnilet_ios_hmi_blur(void *handle);

#ifdef __cplusplus
}
#endif

#endif /* OMNILET_IOS_H */
