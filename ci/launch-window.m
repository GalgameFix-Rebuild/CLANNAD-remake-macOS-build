// Native LaunchServices/WindowServer observation for an ephemeral CI app.
// Does not capture screen contents, read accessibility data or inject input.
#import <Cocoa/Cocoa.h>
#import <CoreGraphics/CoreGraphics.h>
#include <stdio.h>
#import <dispatch/dispatch.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <libproc.h>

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

// Aliases are accepted only if they identify the same filesystem object.
static BOOL sameObject(NSString *a, NSString *b) {
    if (!a || !b) return NO;
    struct stat first, second;
    return stat(a.fileSystemRepresentation, &first) == 0 &&
           stat(b.fileSystemRepresentation, &second) == 0 &&
           first.st_dev == second.st_dev && first.st_ino == second.st_ino;
}

// Only diagnose executable identity of the exact callback PID.
static BOOL sameExecutable(pid_t pid, NSURL *expected) {
    char path[PROC_PIDPATHINFO_MAXSIZE] = {0};
    if (pid <= 0 || proc_pidpath(pid, path, sizeof path) <= 0) return NO;
    NSString *actual = [NSString stringWithUTF8String:path];
    return sameObject(actual, expected.URLByResolvingSymlinksInPath.path);
}

static void summarizeLog(NSString *path, NSString *home) {
    NSFileHandle *handle = [NSFileHandle fileHandleForReadingAtPath:path];
    if (!handle) return;
    unsigned long long size = [handle seekToEndOfFile];
    [handle seekToFileOffset:size > 16384 ? size - 16384 : 0];
    NSData *tail = [handle readDataOfLength:16384];
    [handle closeFile];
    const unsigned char *bytes = tail.bytes;
    NSUInteger offset = 0;
    while (offset < tail.length && (bytes[offset] & 0xc0) == 0x80) ++offset;
    NSData *aligned = [tail subdataWithRange:NSMakeRange(offset, tail.length - offset)];
    NSString *text = [[NSString alloc] initWithData:aligned encoding:NSUTF8StringEncoding];
    if (!text) return;
    unsigned count = 0;
    for (NSString *line in [text componentsSeparatedByCharactersInSet:NSCharacterSet.newlineCharacterSet]) {
        if (![line hasPrefix:@"Renderer:"] && ![line hasPrefix:@"MACOS_RESOURCE_ROOT_SOURCE="] && ![line hasPrefix:@"Error:"] &&
            ![line hasPrefix:@"dyld"] && ![line hasPrefix:@"thread 'main' panicked"] &&
            ![line hasPrefix:@"Caused by:"]) continue;
        NSString *trimmed = [line stringByReplacingOccurrencesOfString:home withString:@"<private-home>"];
        trimmed = [[trimmed componentsSeparatedByCharactersInSet:NSCharacterSet.controlCharacterSet]
                   componentsJoinedByString:@" "];
        if (trimmed.length > 240) trimmed = [trimmed substringToIndex:240];
        printf("DIRECT_TECHNICAL_LOG: %s\n", trimmed.UTF8String);
        if (++count == 10) break;
    }
}

static int directLaunch(NSURL *executable, NSArray<NSString *> *arguments,
                        NSDictionary<NSString *, NSString *> *environment, NSString *home) {
    // NSTask provides an owned child handle and exit status even if app registration
    // fails. It is not a Finder/LaunchServices or dialog-selection result.
    NSString *log = [home stringByAppendingPathComponent:@"direct-launch.log"];
    if (![NSFileManager.defaultManager createFileAtPath:log contents:nil attributes:@{NSFilePosixPermissions:@0600}])
        return 2;
    NSFileHandle *output = [NSFileHandle fileHandleForWritingAtPath:log];
    if (!output) return 2;
    NSTask *task = [NSTask new];
    task.executableURL = executable;
    task.arguments = arguments;
    task.environment = environment;
    task.currentDirectoryURL = [NSURL fileURLWithPath:home isDirectory:YES];
    task.standardOutput = output;
    task.standardError = output;
    NSError *error = nil;
    if (![task launchAndReturnError:&error]) {
        fprintf(stderr, "DIRECT_CHILD_LAUNCH=FAIL error=%ld\n", (long)error.code);
        return 9;
    }
    pid_t pid = task.processIdentifier;
    printf("DIRECT_CHILD_LAUNCH=PASS pid=%d\n", pid);
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:60.0];
    BOOL observed = NO;
    while (task.running && [deadline timeIntervalSinceNow] > 0) {
        NSDictionary *attributes = [NSFileManager.defaultManager attributesOfItemAtPath:log error:NULL];
        if ([attributes[NSFileSize] unsignedLongLongValue] > 1024 * 1024) {
            fprintf(stderr, "DIRECT_LOG_LIMIT=REACHED\n"); break;
        }
        if (hasOnscreenWindow(pid)) { observed = YES; break; }
        tick();
    }
    if (observed) {
        deadline = [NSDate dateWithTimeIntervalSinceNow:2.0];
        while (task.running && [deadline timeIntervalSinceNow] > 0) tick();
        observed = task.running && hasOnscreenWindow(pid);
    }
    printf("DIRECT_CHILD_ONSCREEN_LAYER0_WINDOW=%s\n", observed ? "PASS" : "FAIL");
    BOOL wasRunning = task.running;
    if (wasRunning) {
        [task terminate];
        deadline = [NSDate dateWithTimeIntervalSinceNow:10.0];
        while (task.running && [deadline timeIntervalSinceNow] > 0) tick();
    }
    if (task.running) {
        fprintf(stderr, "DIRECT_CHILD_EXIT=FAIL\n");
        return 7;
    }
    [output closeFile];
    printf("DIRECT_CHILD_EXIT=PASS code=%d reason=%ld requested_stop=%d\n",
           task.terminationStatus, (long)task.terminationReason, wasRunning);
    summarizeLog(log,home);
    return observed && wasRunning ? 0 : 9;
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
        NSBundle *bundle = [NSBundle bundleWithURL:url];
        NSString *identifier = bundle.bundleIdentifier;
        NSURL *executable = bundle.executableURL;
        if (!identifier || !executable) return 2;
        for (NSRunningApplication *existing in [NSRunningApplication runningApplicationsWithBundleIdentifier:identifier]) {
            if (sameObject(existing.bundleURL.path, url.path) || [existing.bundleURL.URLByResolvingSymlinksInPath.path isEqualToString:canonical]) {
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
        config.allowsRunningApplicationSubstitution = NO;
        config.activates = YES;
        config.arguments = arguments;
        // Minimal launch environment; do not inherit CI variables or user records.
        config.environment = @{@"HOME":home,
                               @"TMPDIR":[home stringByAppendingPathComponent:@"tmp"],
                               @"PATH":environment[@"PATH"] ?: @"/usr/bin:/bin",
                               @"LANG":@"en_US.UTF-8"};
        if ([environment[@"NATIVE_DIRECT_CHILD"] isEqualToString:@"1"]) {
            return directLaunch(executable, arguments, config.environment, home);
        }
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
        pid_t pid = app.processIdentifier;
        // Some metadata becomes available only once process registration finishes.
        NSDate *registration = [NSDate dateWithTimeIntervalSinceNow:3.0];
        while (!app.terminated && !app.bundleURL && [registration timeIntervalSinceNow] > 0) tick();
        BOOL bundlePath = [app.bundleURL.URLByResolvingSymlinksInPath.path isEqualToString:canonical];
        BOOL bundleObject = sameObject(app.bundleURL.path, url.path);
        BOOL executableObject = sameExecutable(pid, executable);
        BOOL identifierMatches = [app.bundleIdentifier isEqualToString:identifier];
        printf("LAUNCH_IDENTITY_DIAGNOSTIC bundle_present=%d bundle_path=%d bundle_object=%d executable_object=%d identifier_matches=%d terminated=%d finished_launching=%d reported_exe_present=%d\n",
               app.bundleURL != nil, bundlePath, bundleObject, executableObject, identifierMatches, app.terminated, app.finishedLaunching, app.executableURL != nil);
        if (app.terminated) return 5;
        // Same filesystem bundle object, exact kernel executable and matching
        // identifier. Do not accept another app or a translocated copy.
        if (!(bundleObject && executableObject && identifierMatches)) {
            // A path mismatch is still a test failure. Clean up only the
            // kernel-proven exact executable newly started by this request.
            if (executableObject && app.launchDate &&
                [app.launchDate compare:started] != NSOrderedAscending) {
                [app terminate];
                NSDate *cleanup = [NSDate dateWithTimeIntervalSinceNow:3.0];
                while (!app.terminated && [cleanup timeIntervalSinceNow] > 0) tick();
                if (!app.terminated) [app forceTerminate];
                cleanup = [NSDate dateWithTimeIntervalSinceNow:5.0];
                while (!app.terminated && [cleanup timeIntervalSinceNow] > 0) tick();
                if (!app.terminated) { fprintf(stderr, "OWNED_PROCESS_EXIT=FAIL\n"); return 7; }
            }
            fprintf(stderr, "LAUNCHSERVICES=FAIL (bundle identity mismatch)\n");
            return 4;
        }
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
