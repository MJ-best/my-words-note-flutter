# Keep UniFFI Kotlin bindings & JNA native bridge intact under R8 release shrinking
-keep class uniffi.lexora_ffi.** { *; }
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-dontwarn java.awt.**
-dontwarn javax.swing.**
