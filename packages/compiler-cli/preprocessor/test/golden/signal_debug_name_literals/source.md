# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["app.ts"]
}
```

# /app.ts
```ts
import { Component, computed, signal } from '@angular/core';

// The implicit `debugName` is a string literal of the member's name as written, so a quoted name
// keeps (and escapes) its quotes, and an empty options literal receives only the spread.
@Component({
  selector: 'app-root',
  template: '',
})
export class App {
  count = signal(0);
  empty = computed(() => this.count() * 2, {});
  'quoted-name' = signal('');
  "it's" = signal(1);
}
```
