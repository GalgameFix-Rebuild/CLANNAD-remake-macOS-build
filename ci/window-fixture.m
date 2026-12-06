// Synthetic platform fixture: no game content or resources.
#import <Cocoa/Cocoa.h>
#include <stdlib.h>
#include <string.h>
@interface ProbeDelegate : NSObject <NSApplicationDelegate>
@property(nonatomic, strong) NSWindow *window;
@end
@implementation ProbeDelegate
- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    (void)notification;
    self.window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 300, 200)
        styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable
        backing:NSBackingStoreBuffered defer:NO];
    self.window.title = @"Native window probe";
    [self.window center];
    [self.window makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
}
@end
int main(int argc, const char *argv[]) {
    @autoreleasepool {
        const char *home = getenv("HOME");
        if (argc != 2 || !home || strcmp(home, argv[1]) != 0 || getenv("CLANNAD_RESOURCE_ROOT")) return 2;
        NSApplication *app = [NSApplication sharedApplication];
        [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        ProbeDelegate *delegate = [ProbeDelegate new];
        app.delegate = delegate;
        [app run];
    }
    return 0;
}
