// Native LaunchServices/WindowServer observation for an ephemeral CI app.
// Does not capture screen contents, read accessibility data or inject input.
#import <Cocoa/Cocoa.h>
#import <CoreGraphics/CoreGraphics.h>
#include <stdio.h>
#import <dispatch/dispatch.h>
#include <stdlib.h>
#include <string.h>

static void tick(void) {
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.20]];
}

static BOOL hasOnscreenWindow(pid_t pid) {
    CFArrayRef list = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly |
                                               kCGWindowListExcludeDesktopElements,
                                               kCGNullWindowID);
    if (!list) return NO;
    NSArray *windows = CFBridgingRelease(list);
    for (NSDictionary *window in windows) {
        if ([window[(__bridge NSString *)kCGWindowOwnerPID] intValue] != pid) continue;
        NSNumber *layer = window[(__bridge NSString *)kCGWindowLayer];
        NSNumber *alpha = window[(__bridge NSString *)kCGWindowAlpha];
        if (!layer || [layer intValue] != 0 || !alpha || [alpha doubleValue] <= 0.0) continue;
        CGRect bounds;
        NSDictionary *dictionary = window[(__bridge NSString *)kCGWindowBounds];
        if (dictionary && CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)dictionary, &bounds)
            && bounds.size.width >= 100.0 && bounds.size.height >= 100.0) return YES;
    }
    return NO;
}

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        if (argc < 2) return 2;
        NSString *path = [NSString stringWithUTF8String:argv[1]];
        if (!path) return 2;
        NSURL *url = [NSURL fileURLWithPath:path isDirectory:YES];
        NSString *canonical = url.URLByResolvingSymlinksInPath.path;
        NSDictionary<NSString *, NSString *> *environment = NSProcessInfo.processInfo.environment;
        NSString *home = environment[@"NATIVE_SMOKE_HOME"];
        if (!home || ![NSFileManager.defaultManager fileExistsAtPath:home]) return 2;
        BOOL processOnly = [environment[@"NATIVE_PROCESS_ONLY"] isEqualToString:@"1"];
        NSString *identifier = [NSBundle bundleWithURL:url].bundleIdentifier;
        if (!identifier) return 2;
        for (NSRunningApplication *existing in [NSRunningApplication runningApplicationsWithBundleIdentifier:identifier]) {
            if ([existing.bundleURL.URLByResolvingSymlinksInPath.path isEqualToString:canonical]) {
                fprintf(stderr, "REFUSE_EXISTING_INSTANCE\n"); return 2;
            }
        }
        NSMutableArray<NSString *> *arguments = [NSMutableArray array];
        for (int i = 2; i < argc; ++i) {
            NSString *arg = [NSString stringWithUTF8String:argv[i]];
            if (!arg) return 2;
            [arguments addObject:arg];
        }
        NSWorkspaceOpenConfiguration *config = [NSWorkspaceOpenConfiguration configuration];
        config.createsNewApplicationInstance = YES;
        config.activates = YES;
        config.arguments = arguments;
        // Minimal launch environment; do not inherit CI variables or user records.
        config.environment = @{@"HOME":home,
                               @"TMPDIR":[home stringByAppendingPathComponent:@"tmp"],
                               @"PATH":environment[@"PATH"] ?: @"/usr/bin:/bin",
                               @"LANG":@"en_US.UTF-8"};
        __block NSRunningApplication *app = nil;
        __block NSError *failure = nil;
        __block BOOL returned = NO;
        NSDate *started = [NSDate date];
        [[NSWorkspace sharedWorkspace] openApplicationAtURL:url configuration:config
             completionHandler:^(NSRunningApplication *running, NSError *error) {
            dispatch_async(dispatch_get_main_queue(), ^{
                app = running; failure = error; returned = YES;
            });
        }];
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:20.0];
        while (!returned && [deadline timeIntervalSinceNow] > 0) tick();
        if (!returned || !app || failure) {
            // Exact private path + launch date, never any other application.
            for (NSRunningApplication *candidate in [NSRunningApplication runningApplicationsWithBundleIdentifier:identifier]) {
                if ([candidate.bundleURL.URLByResolvingSymlinksInPath.path isEqualToString:canonical] &&
                    candidate.launchDate && [candidate.launchDate compare:started] != NSOrderedAscending) {
                    [candidate terminate];
                    NSDate *cleanup = [NSDate dateWithTimeIntervalSinceNow:3.0];
                    while (!candidate.terminated && [cleanup timeIntervalSinceNow] > 0) tick();
                    if (!candidate.terminated) {
                        [candidate forceTerminate];
                        cleanup = [NSDate dateWithTimeIntervalSinceNow:5.0];
                        while (!candidate.terminated && [cleanup timeIntervalSinceNow] > 0) tick();
                    }
                    if (!candidate.terminated) {
                        fprintf(stderr, "OWNED_PROCESS_EXIT=FAIL\n");
                        return 7;
                    }
                }
            }
            fprintf(stderr, "LAUNCHSERVICES=FAIL (completed=%d error=%ld)\n",
                    returned, (long)failure.code);
            return 3;
        }
        // Only ever terminate the application we just launched, never another app.
        if (![app.bundleURL.URLByResolvingSymlinksInPath.path
              isEqualToString:url.URLByResolvingSymlinksInPath.path]) {
            fprintf(stderr, "LAUNCHSERVICES=FAIL (bundle identity mismatch)\n");
            return 4;
        }
        pid_t pid = app.processIdentifier;
        printf("LAUNCHSERVICES=PASS pid=%d\n", pid);
        BOOL observed = NO;
        if (processOnly) {
            deadline = [NSDate dateWithTimeIntervalSinceNow:5.0];
            while (!app.terminated && [deadline timeIntervalSinceNow] > 0) tick();
            observed = !app.terminated;
            printf("OWNED_PROCESS_LIVENESS=%s\n", observed ? "PASS" : "FAIL");
        } else {
            deadline = [NSDate dateWithTimeIntervalSinceNow:45.0];
            while (!app.terminated && [deadline timeIntervalSinceNow] > 0) {
                if (hasOnscreenWindow(pid)) { observed = YES; break; }
                tick();
            }
            if (observed) {
                deadline = [NSDate dateWithTimeIntervalSinceNow:2.0];
                while (!app.terminated && [deadline timeIntervalSinceNow] > 0) tick();
                observed = !app.terminated && hasOnscreenWindow(pid);
            }
            printf("OWNED_ONSCREEN_LAYER0_WINDOW=%s\n", observed ? "PASS" : "FAIL");
        }
        if (app.terminated) {
            fprintf(stderr, "PROCESS_EARLY_EXIT=YES\n");
            return 5;
        }
        BOOL requested = [app terminate];
        deadline = [NSDate dateWithTimeIntervalSinceNow:12.0];
        while (!app.terminated && [deadline timeIntervalSinceNow] > 0) tick();
        BOOL graceful = requested && app.terminated;
        printf("TERMINATE_REQUEST=%s\n", graceful ? "PASS" : "UNCONFIRMED");
        if (!app.terminated) {
            [app forceTerminate];
            deadline = [NSDate dateWithTimeIntervalSinceNow:5.0];
            while (!app.terminated && [deadline timeIntervalSinceNow] > 0) tick();
        }
        printf("OWNED_PROCESS_EXIT=%s\n", app.terminated ? "PASS" : "FAIL");
        if (!app.terminated) return 7;
        return observed ? 0 : 6;
    }
}
