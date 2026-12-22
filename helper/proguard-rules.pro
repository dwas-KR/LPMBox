-keep class kr.lpmbox.helper.Main {
    public static void main(java.lang.String[]);
}
-keep class kr.lpmbox.helper.** { *; }

-keepattributes *Annotation*,Signature,InnerClasses,EnclosingMethod
-dontwarn android.content.pm.IPackageInstaller
-dontwarn android.content.pm.IPackageManager
-dontwarn android.os.ServiceManager
-dontwarn android.app.ActivityThread
