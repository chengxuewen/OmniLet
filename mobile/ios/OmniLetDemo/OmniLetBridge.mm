#import "OmniLetBridge.h"
#import "omnilet_ios.h"

@interface OmniLetBridge () {
    void *_handle;
}
@property (nonatomic, copy, nullable) OmniLetEventHandler handler;
@end

static void omnilet_event_callback(void *user_data, uint32_t kind, const char *message) {
    if (user_data == NULL) {
        return;
    }
    OmniLetBridge *bridge = (__bridge OmniLetBridge *)user_data;
    NSString *text = message ? [NSString stringWithUTF8String:message] : @"";
    OmniLetEventHandler handler = bridge.handler;
    if (handler != nil) {
        dispatch_async(dispatch_get_main_queue(), ^{
            handler(kind, text);
        });
    }
}

@implementation OmniLetBridge

+ (uint32_t)abiVersion {
    return omnilet_ios_abi_version();
}

- (nullable instancetype)initWithDataDir:(NSString *)dataDir error:(NSError **)error {
    self = [super init];
    if (self == nil) {
        return nil;
    }
    _handle = omnilet_ios_create(dataDir.UTF8String, omnilet_event_callback, (__bridge void *)self);
    if (_handle == NULL) {
        if (error != NULL) {
            *error = [NSError errorWithDomain:@"OmniLetBridge"
                                         code:1
                                     userInfo:@{NSLocalizedDescriptionKey: @"omnilet_ios_create failed"}];
        }
        return nil;
    }
    return self;
}

- (int32_t)setEventHandler:(OmniLetEventHandler)handler {
    self.handler = handler;
    return 0;
}

- (int32_t)attachView:(nullable void *)nativeView {
    return omnilet_ios_attach_view(_handle, nativeView);
}

- (int32_t)openPackage:(NSString *)packageDir {
    return omnilet_ios_open(_handle, packageDir.UTF8String);
}

- (int32_t)foreground {
    return omnilet_ios_foreground(_handle);
}

- (int32_t)background {
    return omnilet_ios_background(_handle);
}

- (int32_t)postEventJSON:(NSString *)json {
    return omnilet_ios_post_event(_handle, json.UTF8String);
}

- (int32_t)storageSet:(NSString *)key value:(NSString *)value {
    return omnilet_ios_storage_set(_handle, key.UTF8String, value.UTF8String);
}

- (nullable NSString *)storageGet:(NSString *)key {
    char *value = omnilet_ios_storage_get(_handle, key.UTF8String);
    if (value == NULL) {
        return nil;
    }
    NSString *text = [NSString stringWithUTF8String:value];
    omnilet_ios_free_string(value);
    return text;
}

- (int32_t)destroy {
    if (_handle == NULL) {
        return 0;
    }
    int32_t code = omnilet_ios_destroy(_handle);
    _handle = NULL;
    return code;
}

- (nullable void *)hmiCreate:(NSString *)hmiDir width:(uint32_t)width height:(uint32_t)height scale:(float)scale {
    return omnilet_ios_hmi_create(hmiDir.UTF8String, width, height, scale);
}

- (int32_t)hmiDestroy:(void *)handle {
    if (handle == NULL) {
        return 0;
    }
    return omnilet_ios_hmi_destroy(handle);
}

- (int32_t)hmiResize:(void *)handle width:(uint32_t)width height:(uint32_t)height {
    return omnilet_ios_hmi_resize(handle, width, height);
}

- (uint32_t)hmiWidth:(void *)handle {
    return omnilet_ios_hmi_width(handle);
}

- (uint32_t)hmiHeight:(void *)handle {
    return omnilet_ios_hmi_height(handle);
}

- (nullable NSData *)hmiRender:(void *)handle {
    if (handle == NULL) {
        return nil;
    }
    uint32_t width = omnilet_ios_hmi_width(handle);
    uint32_t height = omnilet_ios_hmi_height(handle);
    if (width == 0 || height == 0) {
        return nil;
    }
    uint32_t capacity = width * height * 4;
    NSMutableData *data = [NSMutableData dataWithLength:capacity];
    uint32_t written = 0;
    if (omnilet_ios_hmi_render_into(handle, (uint8_t *)data.mutableBytes, capacity, &written) != 0) {
        return nil;
    }
    data.length = written;
    return [data copy];
}

- (int32_t)hmiTap:(void *)handle x:(float)x y:(float)y {
    return omnilet_ios_hmi_tap(handle, x, y);
}

- (int32_t)hmiTapSection:(void *)handle index:(int32_t)index {
    return omnilet_ios_hmi_tap_section(handle, index);
}

- (int32_t)hmiSelectedSection:(void *)handle {
    return omnilet_ios_hmi_selected_section(handle);
}

- (int32_t)hmiPointerTap:(void *)handle x:(float)x y:(float)y {
    return omnilet_ios_hmi_pointer_tap(handle, x, y);
}

- (nullable NSString *)hmiInputValue:(void *)handle {
    char *value = omnilet_ios_hmi_input_value(handle);
    if (value == NULL) {
        return nil;
    }
    NSString *text = [NSString stringWithUTF8String:value];
    omnilet_ios_free_string(value);
    return text;
}

- (int32_t)hmiInputCaret:(void *)handle {
    return omnilet_ios_hmi_input_caret(handle);
}

- (int32_t)hmiInsertText:(void *)handle text:(NSString *)text {
    return omnilet_ios_hmi_insert_text(handle, text.UTF8String);
}

- (int32_t)hmiBackspace:(void *)handle {
    return omnilet_ios_hmi_backspace(handle);
}

- (int32_t)hmiConfirm:(void *)handle {
    return omnilet_ios_hmi_confirm(handle);
}

- (int32_t)hmiBlur:(void *)handle {
    return omnilet_ios_hmi_blur(handle);
}

- (void)dealloc {
    [self destroy];
}

@end
