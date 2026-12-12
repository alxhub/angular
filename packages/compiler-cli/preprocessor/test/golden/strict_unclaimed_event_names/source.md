# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "es2022",
    "module": "es2022"
  },
  "angularCompilerOptions": {
    "strictUnclaimedEventNames": true
  },
  "files": ["app.component.ts"]
}
```

# /app.component.ts
```ts
import {Component, Directive, EventEmitter, Output} from '@angular/core';

@Directive({selector: '[myDir]'})
export class MyDir {
  @Output() valueChange = new EventEmitter<string>();
}

@Component({
  selector: 'app-root',
  imports: [MyDir],
  template: `
    <div myDir (valueChnage)="onChange()"></div>
    <div myDir (valueChange)="onChange()"></div>
    <div myDir (click)="onChange()"></div>
    <div (valueChnage)="onChange()"></div>
  `,
})
export class AppComponent {
  onChange() {}
}
```
