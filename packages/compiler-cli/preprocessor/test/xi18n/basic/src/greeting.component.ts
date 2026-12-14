import {Component} from '@angular/core';

@Component({
  selector: 'app-greeting',
  templateUrl: './greeting.component.html',
})
export class GreetingComponent {
  name = 'World';
  gender = 'female';
  items: string[] = [];
}

@Component({
  selector: 'app-second',
  template: '<div i18n="meaning|desc">Hello, {{ name }}!</div><b i18n>Bold &amp; <i>italic</i></b>',
})
export class SecondComponent {
  name = 'x';
}
