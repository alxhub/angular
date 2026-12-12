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
  "files": ["utf16-decorator-spans.ts"]
}
```

# /utf16-decorator-spans.ts
```typescript
// Ünïcödé before the imports shifts every UTF-16 offset behind it: é 😊 ✓
import { Component, Directive, Inject, Injectable, InjectionToken, Input, Optional } from '@angular/core';

export const LABEL = new InjectionToken<string>('läbel 😊');

/** Ünïcödé in a JSDoc comment: 日本語 */
@Injectable({ providedIn: 'root' })
export class LabelService {
  constructor(@Optional() @Inject(LABEL) readonly label: string | null) {}
}

@Directive({ selector: '[appTooltip]', standalone: true })
export class TooltipDirective {
  @Input('tööltip😊') text = '';

  constructor(@Inject(LABEL) readonly label: string, readonly service: LabelService) {}
}

@Component({
  selector: 'app-root',
  template: `<p>Grüße 😊</p>`,
  standalone: true,
})
export class AppComponent {
  @Input({ alias: 'tîtle😊' }) title = 'çà';

  constructor(@Inject(LABEL) readonly label: string) {}
}
```
