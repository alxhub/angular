# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["i18n_attrs.ts"]
}
```

# /i18n_attrs.ts
```ts
import { Component } from '@angular/core';

// A translated static attribute is const-collected with the variable holding its message,
// wrapped in the sanitizer (or validator) of its security context. Translated bindings become
// `ɵɵi18nAttributes` expressions, which are not sanitized at compile time.
@Component({
  selector: 'i18n-attr-sanitizers-cmp',
  template: `
    <a href="https://angular.dev" i18n-href title="Docs" i18n-title>docs</a>
    <form action="/submit" i18n-action></form>
    <div style="color: red" i18n-style></div>
    <svg><animate attributeName="opacity" i18n-attributeName></animate></svg>
    <a href="{{ url }}" i18n-href title="Hello {{ name }}" i18n-title>bound</a>
    <img [title]="name" i18n-title alt="Logo" i18n-alt />
  `,
})
export class I18nAttrSanitizersCmp {
  url = 'https://angular.dev';
  name = 'Angular';
}
```
