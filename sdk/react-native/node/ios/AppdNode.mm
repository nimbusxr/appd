#import "AppdNode.h"
#import <UIKit/UIKit.h>

// The edge host as a library (framework/edge/src/ffi.rs), which is linked with this.
extern "C" int32_t appd_edge_start(const char *config);
extern "C" void appd_edge_forget(void);

@implementation AppdNode

RCT_EXPORT_MODULE()

- (instancetype)init {
  // The system wants memory back: what the node remembers of what components said is made again when somebody looks.
  if (self = [super init]) [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(forget) name:UIApplicationDidReceiveMemoryWarningNotification object:nil];
  return self;
}
- (void)forget { appd_edge_forget(); }

- (NSNumber *)start:(NSString *)config {
  NSMutableDictionary *said = [NSJSONSerialization JSONObjectWithData:[config dataUsingEncoding:NSUTF8StringEncoding] options:NSJSONReadingMutableContainers error:nil];
  if (!said) return @(-1);
  // What it compiles is kept in no backup, and the system may empty the folder.
  said[@"caches"] = [[NSFileManager.defaultManager URLsForDirectory:NSCachesDirectory inDomains:NSUserDomainMask].firstObject URLByAppendingPathComponent:@"edge"].path;
  said[@"remembers"] = @YES;
  NSData *all = [NSJSONSerialization dataWithJSONObject:said options:0 error:nil];
  return @(appd_edge_start([[NSString alloc] initWithData:all encoding:NSUTF8StringEncoding].UTF8String));
}

- (NSString *)folder {
  NSURL *folder = [[NSFileManager.defaultManager URLsForDirectory:NSApplicationSupportDirectory inDomains:NSUserDomainMask].firstObject URLByAppendingPathComponent:@"edge"];
  [NSFileManager.defaultManager createDirectoryAtURL:folder withIntermediateDirectories:YES attributes:nil error:nil];
  // (A copy on another device would be a second one that says it is this.)
  [folder setResourceValue:@YES forKey:NSURLIsExcludedFromBackupKey error:nil];
  return folder.path;
}

- (NSString *)says {
  NSDictionary *info = NSBundle.mainBundle.infoDictionary;
  return [NSString stringWithFormat:@"%@ for iOS %@", info[@"CFBundleDisplayName"] ?: info[@"CFBundleName"] ?: @"app", info[@"CFBundleShortVersionString"] ?: @""];
}

- (std::shared_ptr<facebook::react::TurboModule>)getTurboModule:(const facebook::react::ObjCTurboModule::InitParams &)params {
  return std::make_shared<facebook::react::NativeAppdNodeSpecJSI>(params);
}

@end
