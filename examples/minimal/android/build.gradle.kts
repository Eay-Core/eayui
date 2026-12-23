plugins {
    id("com.android.application") version "8.12.1"
}

android {
    namespace = "dev.eayui.minimal"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.eayui.minimal"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1.0"
    }
}

dependencies {
    // The version whose native half android-activity 0.6.1 contains; keep them equal.
    implementation("androidx.games:games-activity:4.4.0")
    // GameActivity needs these but does not declare them.
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.core:core:1.16.0")
    // AndroidX asks for mixed Kotlin versions that contain the same classes; this aligns them.
    implementation(platform("org.jetbrains.kotlin:kotlin-bom:1.8.22"))
}
