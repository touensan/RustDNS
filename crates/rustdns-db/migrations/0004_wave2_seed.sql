INSERT IGNORE INTO `sys_menu` (`menu_id`,`parent_id`,`order_num`,`menu_name`,`path`,`menu_type`,`component`,`query`,`perms`) VALUES
(3063,3060,16,'记录类型','record-type','C','dnsr1/domain/recordType',NULL,'dnsr1:domain:edit'),
(3064,3060,17,'解析套餐','domain-plan','C','dnsr1/domain/plan',NULL,'dnsr1:domain:plan:list'),
(2410,3060,18,'域名标签','domain-tag','C','dnsr1/domain/tag',NULL,'dnsr1:domain:tag:list'),
(2100,0,25,'反代管理','proxy','M',NULL,NULL,NULL),
(2101,2100,26,'反代节点','node','C','dnsr1/proxy/node',NULL,'dnsr1:proxy:node:list'),
(2102,2100,27,'反代站点','site','C','dnsr1/proxy/site',NULL,'dnsr1:proxy:site:list'),
(3091,3090,11,'反代日志','proxy-log','C','dnsr1/proxy/log',NULL,'dnsr1:proxy:log:list');
