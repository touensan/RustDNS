<?php
// The adapter build statically links namespaced sources. No dynamic includes.
namespace think\facade {
    class Cache {
        public static function get($key) { return cache($key); }
        public static function set($key,$value,$ttl) { cache($key,$value); }
        public static function delete($key) { cache($key,null); }
    }
}
namespace {
use app\lib\{DnsHelper,CertHelper};
function cache($key,...$args) {
    static $values=[];
    if ($args) $values[$key]=$args[0];
    return $values[$key]??null;
}
function request(){return new class {function post($k){return null;}};}
function app(){return new class {
    function getRuntimePath(){return getcwd().'/';}
    function getBasePath(){return getcwd().'/';}
};}
function runtime_path(){return getcwd().'/';}
function getSid(){return bin2hex(random_bytes(16));}
function random($length,$numeric=false){
    $alphabet=$numeric?'0123456789':'0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ';
    $value='';
    for($i=0;$i<$length;$i++)$value.=$alphabet[random_int(0,strlen($alphabet)-1)];
    return $value;
}
function input($key,$default=null){return $default;}
function config_get($key){return null;}
function isNullOrEmpty($v){return $v===null||$v==='';}
function getMillisecond(){return (int)(microtime(true)*1000);}
function convertDomainToAscii($d){return idn_to_ascii($d)?:$d;}
function convertDomainToUtf8($d){return idn_to_utf8($d)?:$d;}
function getMainDomain($name){
    $name=rtrim(strtolower($name),'.');
    $root=$GLOBALS['root'];
    if($name===$root||str_ends_with($name,'.'.$root))return $root;
    throw new Exception('zone mismatch');
}
function clearDirectory($dir){} // Parent removes the entire private per-request directory.
function curl_set_proxy($ch){throw new Exception('no proxy');}
function rd_execute($ch){
    curl_setopt_array($ch,[CURLOPT_PROTOCOLS=>CURLPROTO_HTTPS,CURLOPT_FOLLOWLOCATION=>false,
        CURLOPT_SSL_VERIFYPEER=>true,CURLOPT_SSL_VERIFYHOST=>2,CURLOPT_CONNECTTIMEOUT=>6,CURLOPT_TIMEOUT=>24]);
    return curl_exec($ch);
}
function get_curl($url,$post=0,$referer=0,$cookie=0,$ua=0,$nobody=0,$headers=[]){
    if($ua)$headers['User-Agent']=$ua;
    return http_request($url,$post?:null,$referer,$cookie,$headers)['body'];
}
function http_request($url,$data=null,$referer=null,$cookie=null,$headers=null,$proxy=false,$method=null,$timeout=10){
    $ch=curl_init($url);
    $response=[];$raw=[];
    foreach($headers??[] as $k=>$v)foreach((array)$v as $item)$raw[]=is_int($k)?$item:"$k: $item";
    if($referer)curl_setopt($ch,CURLOPT_REFERER,$referer);
    if($cookie)curl_setopt($ch,CURLOPT_COOKIE,$cookie);
    $method=$method?:($data?'POST':'GET');
    if($data!==null && $method!=='GET'){
        if(is_array($data))$data=str_contains(strtolower($headers['Content-Type']??''),'json')?json_encode($data):http_build_query($data);
        if(is_string($data)&&in_array(substr($data,0,1),['{','['])&&!isset($headers['Content-Type']))$raw[]='Content-Type: application/json';
        curl_setopt($ch,CURLOPT_POSTFIELDS,$data);
    }
    curl_setopt_array($ch,[CURLOPT_HTTPHEADER=>$raw,CURLOPT_CUSTOMREQUEST=>$method,CURLOPT_RETURNTRANSFER=>true,
        CURLOPT_USERAGENT=>'RustDNS/1',CURLOPT_HEADERFUNCTION=>function($ch,$line)use(&$response){
            if(str_contains($line,':')){[$k,$v]=explode(':',$line,2);$response[trim($k)][]=trim($v);}
            return strlen($line);
        }]);
    $body=rd_execute($ch);
    if($body===false)throw new Exception('transport');
    return ['body'=>$body,'headers'=>$response,'code'=>curl_getinfo($ch,CURLINFO_RESPONSE_CODE),
        'redirect_url'=>$response['Location'][0]??''];
}
function plugins(){
    $result=[];
    foreach(['dns'=>DnsHelper::$dns_config,'cert'=>CertHelper::$cert_config] as $family=>$items){
        foreach($items as $id=>$item){
            $class="app\\lib\\$family\\$id";
            if(!class_exists($class,false))throw new Exception('class missing');
            $inputs=[];
            foreach(['fields'=>$item['inputs']??$item['config']??[],'target'=>$item['taskinputs']??[]] as $kind=>$fields){
                foreach($fields as $key=>$f){
                    if(in_array($key,['proxy','proxy_url','cmd','cmd_pre'],true)) continue;
                    $inputs[$kind][]=['key'=>$key,'name'=>strip_tags($f['name']??$key),'required'=>!empty($f['required'])&&empty($f['show']),
                        'type'=>$f['type']??'input','options'=>(object)($f['options']??[]),'value'=>(string)($f['value']??''),
                        'hint'=>strip_tags($f['placeholder']??'')];
                }
            }
            $result[$family][$id]=['name'=>$item['name'],'fields'=>$inputs['fields']??[],'target'=>$inputs['target']??[]];
        }
    }
    return $result;
}
function run_plugin($q){
    $catalog=plugins();
    $action=$q['action'];
    if($action==='catalog'){
        foreach(['curl','openssl','mbstring','intl','zip','dom','simplexml'] as $ext)if(!extension_loaded($ext))throw new Exception('extension');
        if(PHP_VERSION_ID<80100 || PHP_SAPI!=='cli')throw new Exception('runtime');
        return ['php'=>PHP_VERSION,'ssh2'=>extension_loaded('ssh2'),'yaml'=>extension_loaded('yaml'),'plugins'=>$catalog];
    }
    $family=$q['family'];$id=$q['provider'];
    $item=$catalog[$family][$id]??throw new Exception('plugin');
    $config=['proxy'=>0];$task=[];
    foreach($item['fields'] as $f)$config[$f['key']]=$q['config'][$f['key']]??$f['value'];
    foreach($item['target'] as $f)$task[$f['key']]=$q['task'][$f['key']]??$f['value'];
    if($family==='dns'){
        $config['domain']=$q['domain']??'';$config['domainid']=$q['zone']??'';
        $class="app\\lib\\dns\\$id";
        $client=new $class($config);
        $rid=$q['recordId']??'';
        $page=$q['page']??1;$limit=$q['limit']??20;
        $host=$q['host']??null;
        $line=$q['line']??'default';
        if($line==='default')$line=(new ReflectionMethod($client,'addDomainRecord'))->getParameters()[3]->getDefaultValue();
        $args=[$host,$q['type']??'A',$q['value']??'',$line,$q['ttl']??600,$q['mx']??10,$q['weight']??null,$q['remark']??null];
        if(in_array($id,['technitium','powerdns'])&&in_array($action,['update','delete','status','info'])){
            if($client->getDomainRecords(1,10000)===false)throw new Exception('records');
        }
        return match($action){
            'check'=>$client->check(),
            'domains'=>$client->getDomainList($q['keyword']??null,$page,$limit),
            'records'=>$host===null?$client->getDomainRecords($page,$limit):$client->getSubDomainRecords($host,$page,$limit),
            'add'=>$client->addDomainRecord(...$args),
            'update'=>$client->updateDomainRecord($rid,...$args),
            'delete'=>$client->deleteDomainRecord($rid),
            'status'=>$client->setDomainRecordStatus($rid,$q['status']),
            'remark'=>$client->updateDomainRecordRemark($rid,$q['remark']),
            'info'=>$client->getDomainRecordInfo($rid),
            'logs'=>$client->getDomainRecordLog($page,$limit),
            'lines'=>$client->getRecordLine(),
            'ttl'=>$client->getMinTTL(),
            'zoneAdd'=>$client->addDomain($config['domain']),
            default=>throw new Exception('operation')
        };
    }
    if($family==='cert'){
        $state=$q['state']??[];
        $domains=$state['domains']??$q['domains']??[];
        $GLOBALS['root']=$state['root']??$q['root']??'';
        $client=CertHelper::getModel2($id,$config,$state['ext']??null);
        $client->setLogger(static function($msg){});
        if($action==='check')return ['ext'=>$client->register()];
        $order=$state['order']??[];
        if($action==='issue'){
            if(!$domains||!$GLOBALS['root'])throw new Exception('domains');
            foreach($domains as $d)getMainDomain($d);
            $client->buyCert($domains,$order);
            $records=$client->createOrder($domains,$order,'RSA',2048);
            return ['ext'=>$state['ext']??null,'domains'=>$domains,'root'=>$GLOBALS['root'],'order'=>$order,'records'=>$records];
        }
        if(!$order)throw new Exception('order');
        if($action==='finish'){
            $client->authOrder($domains,$order);
            if(!$client->getAuthStatus($domains,$order))throw new Exception('pending');
            $cert=$client->finalizeOrder($domains,$order,'RSA',2048);
            if(!openssl_x509_check_private_key($cert['fullchain'],$cert['private_key']))throw new Exception('key mismatch');
            return $cert;
        }
        if($action==='cancel'){$client->cancel($order);return true;}
    }
    throw new Exception('unknown');
}
function rd_main($encoded){
    ob_start();
    try{
        $data=run_plugin(json_decode(base64_decode($encoded,true),true,64,JSON_THROW_ON_ERROR));
        if($data===false)throw new Exception('rejected');
        $out=json_encode(['ok'=>true,'data'=>$data],JSON_THROW_ON_ERROR|JSON_INVALID_UTF8_SUBSTITUTE);
    }catch(Throwable $e){$out='{"ok":false}';}
    ob_end_clean();
    echo $out;
}
}
