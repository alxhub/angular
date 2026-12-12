# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "es2022",
    "module": "es2022"
  },
  "angularCompilerOptions": {
    "strictUnknownElements": true
  },
  "files": ["app.component.ts"]
}
```

# /app.component.ts
```ts
import {Component, Directive} from '@angular/core';

@Directive({selector: '[dirAttr]'})
export class DirAttr {}

@Directive({selector: 'known-el'})
export class KnownEl {}

@Component({
  selector: 'app-root',
  imports: [DirAttr, KnownEl],
  template: `
    <foo-bar dirAttr></foo-bar>
    <known-el dirAttr></known-el>
    <div dirAttr></div>
  `,
})
export class AppComponent {}
```
