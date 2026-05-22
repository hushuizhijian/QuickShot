// src/i18n/index.ts
import enUS from './en-US';
import zhCN from './zh-CN';
import type { TranslationKeys } from './en-US';

type Translations = Record<string, TranslationKeys>;

const translations: Translations = {
  'en-US': enUS,
  'zh-CN': zhCN,
};

let currentLanguage: keyof Translations = 'zh-CN';
let currentTranslations: TranslationKeys = translations[currentLanguage];

/**
 * 设置语言
 * @param language 语言代码 ('en-US' | 'zh-CN')
 */
export function setLanguage(language: keyof Translations): void {
  if (!translations[language]) {
    console.warn(`[i18n] Language "${language}" not found, falling back to "zh-CN"`);
    currentLanguage = 'zh-CN';
  } else {
    currentLanguage = language;
  }
  currentTranslations = translations[currentLanguage];
  
  document.documentElement.lang = currentLanguage === 'zh-CN' ? 'zh-CN' : 'en';
}

/**
 * 获取当前语言
 */
export function getCurrentLanguage(): keyof Translations {
  return currentLanguage;
}

/**
 * 翻译函数 - 支持嵌套 key 和函数参数
 * @param key 翻译 key，支持点号分隔的嵌套路径
 * @param args 如果翻译值是函数，传入参数
 * @returns 翻译后的字符串
 */
export function t(key: string, ...args: any[]): string {
  const keys = key.split('.');
  let value: any = currentTranslations;

  for (const k of keys) {
    if (value && typeof value === 'object' && k in value) {
      value = value[k];
    } else {
      console.warn(`[i18n] Translation key not found: "${key}"`);
      return key;
    }
  }

  if (typeof value === 'function') {
    return value(...args);
  }

  return String(value);
}

/**
 * 初始化 HTML 元素的 data-i18n 属性
 */
export function initI18nElements(): void {
  const elements = document.querySelectorAll('[data-i18n]');
  elements.forEach((el) => {
    const element = el as HTMLElement;
    const key = element.dataset.i18n!;
    
    if (key) {
      const translatedText = t(key);
      
      const argsAttr = element.dataset.i18nArgs;
      if (argsAttr) {
        try {
          const args = JSON.parse(argsAttr);
          element.textContent = t(key, ...args);
        } catch {
          element.textContent = translatedText;
        }
      } else {
        element.textContent = translatedText;
      }
    }
  });

  const placeholderElements = document.querySelectorAll('[data-i18n-placeholder]');
  placeholderElements.forEach((el) => {
    const element = el as HTMLInputElement | HTMLTextAreaElement;
    const key = element.dataset.i18nPlaceholder!;
    if (key) {
      element.placeholder = t(key);
    }
  });

  const titleElements = document.querySelectorAll('[data-i18n-title]');
  titleElements.forEach((el) => {
    const element = el as HTMLElement;
    const key = element.dataset.i18nTitle!;
    if (key) {
      element.title = t(key);
    }
  });
}

export { translations };
export type { TranslationKeys };
