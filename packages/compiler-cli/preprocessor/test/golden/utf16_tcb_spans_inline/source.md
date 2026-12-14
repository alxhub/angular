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
// Ünïcödé before the classes shifts every UTF-16 offset behind it: é 😊 日本語
import { Component, Directive, Input } from '@angular/core';

@Directive({
  selector: '[appBadge]',
  standalone: true,
  host: { '[attr.title]': "'Grüße 😊 ' + label" },
})
export class BadgeDirective {
  @Input() label = '';
}

@Component({
  selector: 'app-root',
  standalone: true,
  imports: [BadgeDirective],
  host: { '[attr.aria-label]': "'Schließen ✓ ' + title" },
  template: `<p>Grüße 😊 {{ title }}</p>
<span appBadge [label]="title">日本語 {{ count + 1 }}</span>
<unknown-element></unknown-element>
<div [unknownProp]="count"></div>`,
})
export class AppComponent {
  title = 'çà';
  count = 0;
}

// The analyzer's diagnostics are offsets after non-ASCII text too.
@Component({
  selector: 'app-bad-styles',
  standalone: true,
  template: `<b>Ä {{ name }}</b>`,
  styles: [42 as any],
})
export class BadStylesComponent {
  name = 'ö';
}
```
