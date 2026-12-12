# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "ES2022",
    "module": "es2022",
    "moduleResolution": "bundler",
    "experimentalDecorators": true,
    "skipLibCheck": true
  },
  "files": ["app.component.ts"]
}
```

# /app.component.ts
```ts
// Ünïcödé in the component file: é 😊 日本語. Its offsets differ from the templates', so the
// host binding's spans and the template's spans each need their own file's offsets.
import { Component } from '@angular/core';

@Component({
  selector: 'app-root',
  standalone: true,
  templateUrl: './app.component.html',
  host: { '[attr.aria-label]': "'Grüße 😊 ' + title" },
})
export class AppComponent {
  title = 'çà';
  count = 0;
}

@Component({
  selector: 'app-broken',
  standalone: true,
  templateUrl: './broken.component.html',
})
export class BrokenComponent {}
```

# /app.component.html
```html
<h1>Grüße 😊 {{ title }}</h1>
<p>日本語 {{ count + 1 }}</p>
<unknown-element></unknown-element>
<div [unknownProp]="count"></div>
```

# /broken.component.html
```html
<p>Grüße 😊 {{ 'ö' }}</p>
<div></span>
```
