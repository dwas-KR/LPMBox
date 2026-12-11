# Entry point for app_process invocation
-keep class kr.lpmbox.helper.Main {
    public static void main(java.lang.String[]);
}
-keep class kr.lpmbox.helper.** { *; }

# Preserve reflection targets (Android hidden APIs are resolved by name at runtime)
-keepattributes *Annotation*,Signature,InnerClasses,EnclosingMethod
-dontwarn android.content.pm.IPackageInstaller
-dontwarn android.content.pm.IPackageManager
-dontwarn android.os.ServiceManager
-dontwarn android.app.ActivityThread
