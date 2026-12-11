plugins {
    id("com.android.application") version "8.10.1"
    kotlin("android") version "2.0.21"
}

android {
    namespace = "kr.lpmbox.helper"
    compileSdk = 36

    defaultConfig {
        applicationId = "kr.lpmbox.helper"
        minSdk = 24
        targetSdk = 36
        versionCode = 1
        versionName = "1.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    packaging {
        resources.excludes += setOf(
            "META-INF/*.kotlin_module",
            "META-INF/versions/**",
            "kotlin/**",
            "**/*.txt"
        )
    }
}
