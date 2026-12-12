# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["ngsp.component.ts"]
}
```

# /ngsp.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-ngsp',
  template: `<b>a</b>&ngsp;<b>b</b> <span>{{ v }}&ngsp;&ngsp;x</span>`,
  standalone: true,
})
export class NgspComponent {
  v = 1;
}

@Component({
  selector: 'app-ngsp-preserved',
  template: `<b>a</b>&ngsp;<b>b</b>`,
  standalone: true,
  preserveWhitespaces: true,
})
export class NgspPreservedComponent {}
```
