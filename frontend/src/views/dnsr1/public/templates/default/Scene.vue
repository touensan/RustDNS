<template>
  <!-- Signpost on a cloud: names on the boards, websites at the ends. Colours come from the logo. -->
  <svg class="scene" :class="{ night }" viewBox="0 0 776 660" aria-hidden="true">
    <defs>
    <radialGradient id="ps-puff" cx=".4" cy=".22" r=".85"><stop class="c1" offset="0"/><stop class="c2" offset=".55"/><stop class="c3" offset="1"/></radialGradient>
    <radialGradient id="ps-far" cx=".4" cy=".2" r=".9"><stop class="f1" offset="0"/><stop class="f2" offset="1"/></radialGradient>
    <linearGradient id="ps-r1" gradientUnits="userSpaceOnUse" x1="0" y1="430" x2="0" y2="590"><stop class="c1" offset="0"/><stop class="c3" offset="1"/></linearGradient>
    <linearGradient id="ps-r2" gradientUnits="userSpaceOnUse" x1="0" y1="486" x2="0" y2="622"><stop class="c1" offset=".1"/><stop class="c4" offset="1"/></linearGradient>
    <linearGradient id="ps-r3" gradientUnits="userSpaceOnUse" x1="0" y1="546" x2="0" y2="644"><stop class="c1" offset=".2"/><stop class="c4" offset="1"/></linearGradient>
    <linearGradient id="ps-coral" x1=".2" y1="0" x2=".75" y2="1"><stop offset="0" stop-color="#f4796c"/><stop offset="1" stop-color="#d9463f"/></linearGradient>
    <linearGradient id="ps-ray" x1="0" y1="0" x2=".3" y2="1"><stop offset="0" stop-color="#ffe571"/><stop offset="1" stop-color="#ffcf22"/></linearGradient>
    <linearGradient id="ps-roof" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#4a505a"/><stop offset="1" stop-color="#262a31"/></linearGradient>
    <linearGradient id="ps-wall" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fffdf7"/><stop offset="1" stop-color="#f1e7d2"/></linearGradient>
    <linearGradient id="ps-glass" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff0b0"/><stop offset="1" stop-color="#ffd143"/></linearGradient>
    </defs>
    <path d="M384.9 12.3Q392.0 2.0 399.1 12.3L414.3 34.2Q436.6 66.4 470.7 47.1L493.9 33.9Q504.8 27.7 506.8 40.1L510.9 66.5Q517.1 105.2 556.2 102.5L582.8 100.7Q595.3 99.9 591.7 111.9L584.0 137.4Q572.7 175.0 609.1 189.6L633.8 199.5Q645.5 204.1 637.0 213.4L619.0 233.1Q592.6 262.0 619.0 290.9L637.0 310.6Q645.5 319.9 633.8 324.5L609.1 334.4Q572.7 349.0 584.0 386.6L591.7 412.1Q595.3 424.1 582.8 423.3L556.2 421.5Q517.1 418.8 510.9 457.5L506.8 483.9Q504.8 496.3 493.9 490.1L470.7 476.9Q436.6 457.6 414.3 489.8L399.1 511.7Q392.0 522.0 384.9 511.7L369.7 489.8Q347.4 457.6 313.3 476.9L290.1 490.1Q279.2 496.3 277.2 483.9L273.1 457.5Q266.9 418.8 227.8 421.5L201.2 423.3Q188.7 424.1 192.3 412.1L200.0 386.6Q211.3 349.0 174.9 334.4L150.2 324.5Q138.5 319.9 147.0 310.6L165.0 290.9Q191.4 262.0 165.0 233.1L147.0 213.4Q138.5 204.1 150.2 199.5L174.9 189.6Q211.3 175.0 200.0 137.4L192.3 111.9Q188.7 99.9 201.2 100.7L227.8 102.5Q266.9 105.2 273.1 66.5L277.2 40.1Q279.2 27.7 290.1 33.9L313.3 47.1Q347.4 66.4 369.7 34.2Z" fill="url(#ps-ray)"/><circle cx="392" cy="262" r="176" fill="url(#ps-coral)"/>
    <g><circle class="far" cx="118" cy="392" r="52"/><circle class="far" cx="176" cy="356" r="66"/><circle class="far" cx="244" cy="394" r="58"/><circle class="far" cx="300" cy="420" r="46"/><circle class="far" cx="520" cy="392" r="54"/><circle class="far" cx="584" cy="346" r="72"/><circle class="far" cx="660" cy="384" r="62"/><circle class="far" cx="716" cy="420" r="44"/></g>
    <g class="drift"><circle class="puff" cx="596" cy="120" r="20"/><circle class="puff" cx="624" cy="104" r="29"/><circle class="puff" cx="655" cy="118" r="22"/><circle class="puff" cx="676" cy="126" r="15"/></g><g class="drift slow"><circle class="puff" cx="76" cy="218" r="16"/><circle class="puff" cx="100" cy="204" r="24"/><circle class="puff" cx="126" cy="216" r="18"/></g>
    <path d="M70 120C130 168 196 150 214 108" fill="none" stroke="#b9a46a" stroke-width="2.5" stroke-dasharray="3 9" stroke-linecap="round"/><g transform="translate(214 96) rotate(-20)"><path d="M0 0 58-26 34 22 20 10z" fill="#fff"/><path d="M0 0 58-26 20 10z" fill="#e9ecf1"/><path d="M20 10 58-26 24 27z" fill="#c3c9d3"/></g>
    <g class="rear"><circle class="r1" cx="104" cy="524" r="60"/><circle class="r1" cx="176" cy="496" r="62"/><circle class="r1" cx="262" cy="514" r="58"/><circle class="r1" cx="340" cy="494" r="66"/><circle class="r1" cx="430" cy="500" r="68"/><circle class="r1" cx="520" cy="512" r="56"/><circle class="r1" cx="604" cy="498" r="66"/><circle class="r1" cx="684" cy="528" r="56"/></g>
    <g transform="translate(66 498) scale(0.92)"><path d="M-4 0h8l-1-60h-6z" fill="#8a6a4a"/><path d="M0-34l16-16M0-26l-14-14" stroke="#8a6a4a" stroke-width="3.5" fill="none"/><circle cx="-18" cy="-62" r="24" fill="#e9b820"/><circle cx="20" cy="-64" r="25" fill="#f0c22a"/><circle cx="1" cy="-88" r="28" fill="#ffd63a"/><circle cx="-7" cy="-96" r="13" fill="#ffe57a"/><circle cx="-24" cy="-68" r="8" fill="#f8d044"/></g><g transform="translate(284 486) scale(0.78)"><path d="M-4 0h8l-1-60h-6z" fill="#8a6a4a"/><path d="M0-34l16-16M0-26l-14-14" stroke="#8a6a4a" stroke-width="3.5" fill="none"/><circle cx="-18" cy="-62" r="24" fill="#e9b820"/><circle cx="20" cy="-64" r="25" fill="#f0c22a"/><circle cx="1" cy="-88" r="28" fill="#ffd63a"/><circle cx="-7" cy="-96" r="13" fill="#ffe57a"/><circle cx="-24" cy="-68" r="8" fill="#f8d044"/></g><g transform="translate(706 506) scale(0.86)"><path d="M-4 0h8l-1-60h-6z" fill="#8a6a4a"/><path d="M0-34l16-16M0-26l-14-14" stroke="#8a6a4a" stroke-width="3.5" fill="none"/><circle cx="-18" cy="-62" r="24" fill="#e9b820"/><circle cx="20" cy="-64" r="25" fill="#f0c22a"/><circle cx="1" cy="-88" r="28" fill="#ffd63a"/><circle cx="-7" cy="-96" r="13" fill="#ffe57a"/><circle cx="-24" cy="-68" r="8" fill="#f8d044"/></g>
    <g><path d="M110 372h142v118H110z" fill="url(#ps-wall)"/><path d="M222 372h30v118h-30z" fill="#e6d8bb"/>
    <path d="M204 292h22v48h-22z" fill="#c9bda3"/><path d="M200 286h30v10h-30z" fill="#4a505a"/>
    <path d="M92 380 178 302q5-4 10 0l84 78q3 6-4 6H97q-8 0-5-6z" fill="url(#ps-roof)"/><path d="M92 380 178 302q4-3 7-2L108 386H97q-8 0-5-6z" fill="#5b626d"/>
    <path d="M126 410h42v36h-42z" fill="url(#ps-glass)"/><path d="M126 410h42v36h-42zM147 410v36M126 428h42" fill="none" stroke="#4a505a" stroke-width="4"/>
    <path d="M186 490v-66q0-4 4-4h26q4 0 4 4v66z" fill="#e45a52"/><circle cx="212" cy="458" r="3" fill="#fff"/><path d="M178 486h50v8h-50z" fill="#cfc2a6"/>
    <circle cx="182" cy="352" r="11" fill="#ffe27a"/><path d="M120 456h54v9h-54z" fill="#a9855a"/><circle cx="130" cy="453" r="7" fill="#f0c22a"/><circle cx="144" cy="451" r="8" fill="#e45a52"/><circle cx="159" cy="453" r="7" fill="#f0c22a"/></g>
    <g><path d="M514 336h148v156H514z" fill="url(#ps-wall)"/><path d="M640 336h22v156h-22z" fill="#e6d8bb"/><path d="M506 326h164q4 0 4 4v10q0 4-4 4H506q-4 0-4-4v-10q0-4 4-4z" fill="#343941"/>
    <path d="M548 350h84v28h-84z" fill="#343941"/><text class="sign" x="590" y="370" text-anchor="middle" fill="#ffda32">小店</text>
    <path d="M526 424h64v52h-64z" fill="url(#ps-glass)"/><path d="M526 424h64v52h-64z" fill="none" stroke="#4a505a" stroke-width="4"/><path d="M528 462h60" stroke="#a9855a" stroke-width="4"/><path d="M536 460v-12q6-8 12 0v12zM572 460h10v-18h-10z" fill="#e45a52"/><circle cx="561" cy="453" r="7" fill="#fff"/>
    <path d="M606 492v-62h36v62z" fill="#4a505a"/><path d="M611 436h26v32h-26z" fill="#ffe9a0"/>
    <g stroke="#d9b63f" stroke-width=".8"><path d="M506 386h23l-3.2 34a11.5 11.5 0 0 1-23 0z" fill="#ffda32"/><path d="M529 386h23l-1.6 34a11.5 11.5 0 0 1-23 0z" fill="#fff"/><path d="M552 386h23l0.0 34a11.5 11.5 0 0 1-23 0z" fill="#ffda32"/><path d="M575 386h23l1.6 34a11.5 11.5 0 0 1-23 0z" fill="#fff"/><path d="M598 386h23l3.2 34a11.5 11.5 0 0 1-23 0z" fill="#ffda32"/><path d="M621 386h23l4.8 34a11.5 11.5 0 0 1-23 0z" fill="#fff"/><path d="M644 386h23l6.4 34a11.5 11.5 0 0 1-23 0z" fill="#ffda32"/></g><path d="M506 384h161v6H506z" fill="#d9a916"/></g>
    <g><path d="M384 168h16v352h-16z" fill="#555c67"/><path d="M393 168h7v352h-7z" fill="#343941"/><path d="M380 160h24q3 0 3 3v8h-30v-8q0-3 3-3z" fill="#343941"/></g>
    <g class="third"><path d="M485.84000000000003 296a8 8 0 0 1 8 8v38a8 8 0 0 1-8 8H255.84q-5 0-8-4l-20-19q-4-4 0-8l20-19q3-4 8-4z" transform="translate(0 7)" fill="#14161a"/><path d="M485.84000000000003 296a8 8 0 0 1 8 8v38a8 8 0 0 1-8 8H255.84q-5 0-8-4l-20-19q-4-4 0-8l20-19q3-4 8-4z" fill="#2b2f36"/><circle cx="392" cy="305" r="3" fill="#14161a"/><circle cx="392" cy="341" r="3" fill="#14161a"/><text x="368.84000000000003" y="331" text-anchor="middle" fill="#fff" :font-size="size">photo.{{ suffix }}</text></g>
    <g class="second"><path d="M300.44 226a8 8 0 0 0-8 8v38a8 8 0 0 0 8 8H524.44q5 0 8-4l20-19q4-4 0-8l-20-19q-3-4-8-4z" transform="translate(0 7)" fill="#c8ccd4"/><path d="M300.44 226a8 8 0 0 0-8 8v38a8 8 0 0 0 8 8H524.44q5 0 8-4l20-19q4-4 0-8l-20-19q-3-4-8-4z" fill="#ffffff"/><circle cx="392" cy="235" r="3" fill="#c8ccd4"/><circle cx="392" cy="271" r="3" fill="#c8ccd4"/><text x="414.44000000000005" y="261" text-anchor="middle" fill="#1e2126" :font-size="size">shop.{{ suffix }}</text></g>
    <g class="first"><path d="M494.96000000000004 150a8 8 0 0 1 8 8v38a8 8 0 0 1-8 8H240.96q-5 0-8-4l-20-19q-4-4 0-8l20-19q3-4 8-4z" transform="translate(0 7)" fill="#c99c0e"/><path d="M494.96000000000004 150a8 8 0 0 1 8 8v38a8 8 0 0 1-8 8H240.96q-5 0-8-4l-20-19q-4-4 0-8l20-19q3-4 8-4z" fill="#ffda32"/><circle cx="392" cy="159" r="3" fill="#c99c0e"/><circle cx="392" cy="195" r="3" fill="#c99c0e"/><text x="365.96000000000004" y="185" text-anchor="middle" fill="#1e2126" :font-size="size">blog.{{ suffix }}</text></g>
    <g><circle class="r2" cx="62" cy="572" r="42"/><circle class="r2" cx="120" cy="556" r="56"/><circle class="r2" cx="196" cy="566" r="46"/><circle class="r2" cx="272" cy="548" r="62"/><circle class="r2" cx="352" cy="570" r="46"/><circle class="r2" cx="424" cy="554" r="56"/><circle class="r2" cx="500" cy="572" r="44"/><circle class="r2" cx="576" cy="550" r="60"/><circle class="r2" cx="654" cy="562" r="52"/><circle class="r2" cx="716" cy="580" r="36"/><rect class="r2" x="40" y="566" width="696" height="50" rx="25"/></g>
    <g><circle class="r3" cx="150" cy="606" r="34"/><circle class="r3" cx="206" cy="592" r="46"/><circle class="r3" cx="268" cy="604" r="36"/><circle class="r3" cx="330" cy="612" r="26"/><circle class="r3" cx="438" cy="610" r="30"/><circle class="r3" cx="496" cy="594" r="46"/><circle class="r3" cx="560" cy="602" r="38"/><circle class="r3" cx="612" cy="612" r="26"/><rect class="r3" x="116" y="602" width="522" height="38" rx="19"/></g>
  </svg>
</template>

<script>
export default {
  name: 'PortalScene',
  props: { suffix: String, night: Boolean },
  computed: {
    // Long names shrink instead of running off the board. "photo." is the longest of the three.
    size() { return Math.min(22, 390 / ('photo.' + this.suffix).length).toFixed(1) }
  }
}
</script>

<style scoped>
.scene { display:block; width:100%; height:auto; }
text { font-family:-apple-system,BlinkMacSystemFont,"Segoe UI","PingFang SC","Microsoft YaHei","Noto Sans CJK SC",sans-serif; font-weight:700; }
.sign { font-size:17px; letter-spacing:4px; }
.puff { fill:url(#ps-puff); }
.far { fill:url(#ps-far); }
.r1 { fill:url(#ps-r1); }
.r2 { fill:url(#ps-r2); }
.r3 { fill:url(#ps-r3); }
.c1 { stop-color:#fff; }
.c2 { stop-color:#fbfbfd; }
.c3 { stop-color:#d5dae4; }
.c4 { stop-color:#dfe3eb; }
.f1 { stop-color:#fffdf5; }
.f2 { stop-color:#f1e2b4; }
.night .c1 { stop-color:#8d96a5; }
.night .c2 { stop-color:#626b79; }
.night .c3 { stop-color:#363d48; }
.night .c4 { stop-color:#454d59; }
.night .f1 { stop-color:#4a515d; }
.night .f2 { stop-color:#2d333c; }
.drift { animation:drift 14s ease-in-out infinite alternate; }
.slow { animation-duration:20s; animation-direction:alternate-reverse; }
@keyframes drift { from { transform:translateX(-9px); } to { transform:translateX(9px); } }
@media (prefers-reduced-motion:reduce) { .drift { animation:none; } }
</style>
