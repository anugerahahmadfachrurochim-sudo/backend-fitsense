import { getAnalytics, isSupported, type Analytics } from 'firebase/analytics';
import { initializeApp, type FirebaseApp } from 'firebase/app';

/**
 * Firebase web configuration comes from Vite env variables so the same
 * template works for every environment. Firebase web keys are public client
 * identifiers, not server secrets.
 */
const firebaseConfig = {
    apiKey: import.meta.env.VITE_FIREBASE_API_KEY,
    authDomain: import.meta.env.VITE_FIREBASE_AUTH_DOMAIN,
    projectId: import.meta.env.VITE_FIREBASE_PROJECT_ID,
    storageBucket: import.meta.env.VITE_FIREBASE_STORAGE_BUCKET,
    messagingSenderId: import.meta.env.VITE_FIREBASE_MESSAGING_SENDER_ID,
    appId: import.meta.env.VITE_FIREBASE_APP_ID,
    measurementId: import.meta.env.VITE_FIREBASE_MEASUREMENT_ID,
};

export const firebaseApp: FirebaseApp | null = firebaseConfig.apiKey
    ? initializeApp(firebaseConfig)
    : null;

/** Analytics only initializes in a supported browser with a measurement id. */
export async function initAnalytics(): Promise<Analytics | null> {
    if (!firebaseApp || !firebaseConfig.measurementId) return null;
    if (typeof window === 'undefined' || !(await isSupported())) return null;
    return getAnalytics(firebaseApp);
}
