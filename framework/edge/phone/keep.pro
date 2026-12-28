# What only the device host calls (framework/edge/), which nothing here can see.
-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }
-keepclasseswithmembers class us.nimbusxr.appd.EdgeHost { native <methods>; }
-keep class us.nimbusxr.appd.EdgeHost
