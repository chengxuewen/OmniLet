#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

typedef void (^OmniLetEventHandler)(uint32_t kind, NSString *message);

@interface OmniLetBridge : NSObject

+ (uint32_t)abiVersion;
- (nullable instancetype)initWithDataDir:(NSString *)dataDir error:(NSError **)error;
- (int32_t)setEventHandler:(OmniLetEventHandler)handler;
- (int32_t)attachView:(nullable void *)nativeView;
- (int32_t)openPackage:(NSString *)packageDir;
- (int32_t)foreground;
- (int32_t)background;
- (int32_t)postEventJSON:(NSString *)json;
- (int32_t)storageSet:(NSString *)key value:(NSString *)value;
- (nullable NSString *)storageGet:(NSString *)key;
- (int32_t)destroy;

@end

NS_ASSUME_NONNULL_END
