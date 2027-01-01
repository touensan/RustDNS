<template>
  <el-form ref="form" :model="form" :rules="rules" label-width="92px">
    <el-form-item label="用户名" prop="userName">
      <el-input v-model="form.userName" maxlength="30" />
    </el-form-item>
    <el-form-item label="用户昵称" prop="nickName">
      <el-input v-model="form.nickName" maxlength="30" />
    </el-form-item>
    <el-form-item label="手机号码" prop="phonenumber">
      <el-input v-model="form.phonenumber" maxlength="11" />
    </el-form-item>
    <el-form-item label="邮箱" prop="email">
      <el-input v-model="form.email" maxlength="50" />
      <div v-if="mailEmailSuffixTip" class="form-tip">{{ mailEmailSuffixTip }}</div>
    </el-form-item>
    <el-form-item v-if="needsEmailCode" label="邮箱验证码" prop="emailCode">
      <el-input v-model="form.emailCode" maxlength="6" placeholder="请输入邮箱验证码">
        <el-button slot="append" :loading="codeSending" :disabled="codeCountdown > 0" @click="sendEmailCode">{{ codeButtonText }}</el-button>
      </el-input>
      <div class="form-tip">{{ emailCodeTip }}</div>
    </el-form-item>
    <el-form-item>
      <el-button type="primary" size="mini" @click="submit">保存</el-button>
      <el-button type="danger" size="mini" @click="close">关闭</el-button>
    </el-form-item>
  </el-form>
</template>

<script>
import { updateUserProfile, sendProfileEmailCode } from "@/api/system/user"

export default {
  props: {
    user: {
      type: Object
    },
    emailVerifyRequired: {
      type: Boolean,
      default: false
    },
    mailEmailSuffixTip: {
      type: String,
      default: ""
    }
  },
  data() {
    const validatePhone = (rule, value, callback) => {
      if (!value) {
        callback()
      } else if (!/^1[3-9]\d{9}$/.test(value)) {
        callback(new Error("请输入正确的手机号码"))
      } else {
        callback()
      }
    }
    const validateEmail = (rule, value, callback) => {
      if (!value) {
        callback()
      } else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value)) {
        callback(new Error("请输入正确的邮箱地址"))
      } else {
        callback()
      }
    }
    const validateEmailCode = (rule, value, callback) => {
      if (this.needsEmailCode && !value) {
        callback(new Error("邮箱验证码不能为空"))
      } else {
        callback()
      }
    }
    return {
      form: {},
      codeSending: false,
      codeCountdown: 0,
      codeTimer: null,
      // 表单校验
      rules: {
        userName: [
          { required: true, message: "用户名不能为空", trigger: "blur" },
          { min: 2, max: 30, message: "用户名长度必须介于 2 和 30 之间", trigger: "blur" },
          { pattern: /^[^<>"'|\\\s]+$/, message: "不能包含空格或非法字符：< > \" ' \\ |", trigger: "blur" }
        ],
        nickName: [
          { max: 30, message: "用户昵称长度不能超过 30 个字符", trigger: "blur" }
        ],
        email: [
          { validator: validateEmail, trigger: ["blur", "change"] }
        ],
        phonenumber: [
          { validator: validatePhone, trigger: "blur" }
        ],
        emailCode: [
          { validator: validateEmailCode, trigger: "blur" }
        ]
      }
    }
  },
  computed: {
    needsEmailCode() {
      return this.emailVerifyRequired && (this.normalized(this.form.userName) !== this.normalized(this.user.userName) ||
        this.normalized(this.form.email) !== this.normalized(this.user.email)
      )
    },
    codeButtonText() {
      return this.codeCountdown > 0 ? `${this.codeCountdown}s` : "发送验证码"
    },
    emailCodeTip() {
      const base = "修改用户名或邮箱时需要邮箱验证码。"
      return this.mailEmailSuffixTip ? base + this.mailEmailSuffixTip : base
    }
  },
  watch: {
    user: {
      handler(user) {
        if (user) {
          this.form = {
            userName: user.userName,
            nickName: user.nickName,
            phonenumber: user.phonenumber,
            email: user.email,
            emailCode: ""
          }
        }
      },
      immediate: true
    }
  },
  beforeDestroy() {
    this.clearCodeTimer()
  },
  methods: {
    normalized(value) {
      return String(value || "").trim()
    },
    sendEmailCode() {
      this.$refs["form"].validateField("email", error => {
        if (error) return
        this.codeSending = true
        sendProfileEmailCode({ email: this.form.email }).then(() => {
          this.$modal.msgSuccess("验证码已发送，请查收邮箱")
          this.startCodeCountdown()
        }).finally(() => {
          this.codeSending = false
        })
      })
    },
    startCodeCountdown() {
      this.clearCodeTimer()
      this.codeCountdown = 60
      this.codeTimer = setInterval(() => {
        this.codeCountdown -= 1
        if (this.codeCountdown <= 0) {
          this.clearCodeTimer()
        }
      }, 1000)
    },
    clearCodeTimer() {
      if (this.codeTimer) {
        clearInterval(this.codeTimer)
        this.codeTimer = null
      }
      if (this.codeCountdown < 0) {
        this.codeCountdown = 0
      }
    },
    submit() {
      this.$refs["form"].validate(valid => {
        if (valid) {
          updateUserProfile(this.form).then(() => {
            this.$modal.msgSuccess("修改成功")
            this.user.userName = this.form.userName
            this.user.nickName = this.form.nickName
            this.user.phonenumber = this.form.phonenumber
            this.user.email = this.form.email
            this.form.emailCode = ""
            this.$emit("refresh")
          })
        }
      })
    },
    close() {
      this.$tab.closePage()
    }
  }
}
</script>

<style scoped>
.form-tip {
  margin-top: 6px;
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 18px;
}
</style>
