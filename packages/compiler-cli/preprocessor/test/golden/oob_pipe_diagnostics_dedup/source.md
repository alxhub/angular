# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "skipLibCheck": true,
    "moduleResolution": "node",
    "target": "es2022",
    "lib": ["es2022", "dom"]
  },
  "angularCompilerOptions": {
    "strictTemplates": true
  },
  "files": ["oob_pipe_diagnostics_dedup.ts"]
}
```

# /oob_pipe_diagnostics_dedup.ts
```ts
import {Component, Directive, Input} from '@angular/core';

@Directive({selector: '[dir]'})
export class GenericDir<T> {
  @Input() dir!: T;
}

@Component({
  selector: 'my-app',
  imports: [GenericDir],
  template: `
    <div [dir]="value | nope"></div>
    {{ value | missing }}
    {{ value | async }}
  `,
})
export class MyApp {
  value = 1;
}
```
