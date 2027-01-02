<?php
// 供应商增减后重新生成：php demo/catalog.php ../crates/rustdns-adapters/plugins > demo/catalog.json
namespace think\facade { class Db {} class Cache {} }
namespace app\lib { interface DnsInterface{} interface CertInterface{} }
namespace {
$d=$argv[1]; require "$d/DnsHelper.php"; require "$d/CertHelper.php"; $out=[];
foreach(['dns'=>\app\lib\DnsHelper::$dns_config,'cert'=>\app\lib\CertHelper::$cert_config] as $f=>$all) foreach($all as $k=>$v){
 if(!is_file("$d/$f/$k.php")) continue;
 $fields=[];
 foreach($v['config']??[] as $key=>$x){ if(in_array($key,['proxy','proxy_url','cmd','cmd_pre'],true)) continue; $fields[]=['key'=>$key,'name'=>$x['name'],'type'=>$x['type']??'input','required'=>!empty($x['required']),'hint'=>$x['placeholder']??'','value'=>$x['value']??'','options'=>(object)($x['options']??[])]; }
 $out[$f][$k]=['name'=>$v['name'],'fields'=>$fields];
}
echo json_encode($out,JSON_UNESCAPED_UNICODE|JSON_UNESCAPED_SLASHES); }
