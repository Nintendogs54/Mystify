#import <UIKit/UIKit.h>

#ifdef __cplusplus
extern "C" {
#endif
void start_winit_app(void);
#ifdef __cplusplus
}
#endif

int main(int argc, char *argv[]) {
    @autoreleasepool {
        start_winit_app();
    }
    return 0;
}
